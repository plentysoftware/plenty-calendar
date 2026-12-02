package family.plenty.calendar

import android.content.Context
import family.plenty.connect.ConnectClient
import family.plenty.connect.ConnectPull
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import org.fossify.calendar.R
import org.fossify.calendar.extensions.eventsDB
import org.fossify.calendar.extensions.eventsHelper
import org.fossify.calendar.helpers.REMINDER_OFF
import org.fossify.calendar.helpers.SOURCE_IMPORTED_ICS
import org.fossify.calendar.models.CalendarEntity
import org.fossify.calendar.models.Event
import org.json.JSONObject

/**
 * Household calendars: share one of your own calendars with everyone on your Plenty Connect server, and see
 * the ones they share with you. Other people's calendars appear here as their own calendars (named
 * "Their calendar · Household"), kept up to date from the server. Change them on the phone they belong to.
 *
 * Home Assistant's calendars come the same way (named "… · Home Assistant"). Where Home Assistant can change a
 * calendar (Local Calendar, CalDAV...), what you add, change or delete in it here goes back to Home Assistant on
 * the next sync ([sendHaChanges]); the ones Home Assistant can only read are put back as they were.
 */
object HouseholdCalendars {
    private const val PREFS = "plenty_calendar_household"
    private const val SHARED = "shared"
    private const val MIRRORS = "mirrors"
    private const val HA_CAPS = "ha_caps"
    private const val HA_SEEN = "ha_seen"

    /** True while [pull] writes the server's copy, so those writes aren't sent back. */
    @Volatile
    var pulling = false
        private set
    const val IMPORT_PREFIX = "plenty-connect:"

    private fun prefs(c: Context) = c.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    /** Your own calendars you share with the household (their local ids). */
    fun shared(c: Context): Set<Long> = prefs(c).getStringSet(SHARED, emptySet())!!.mapNotNull { it.toLongOrNull() }.toSet()

    fun setShared(c: Context, id: Long, on: Boolean) {
        val now = shared(c).toMutableSet()
        if (on) now.add(id) else now.remove(id)
        prefs(c).edit().putStringSet(SHARED, now.map { it.toString() }.toSet()).apply()
    }

    /** The server's calendar record id → this phone's calendar showing it. */
    private fun mirrors(c: Context): MutableMap<String, Long> {
        val o = try {
            JSONObject(prefs(c).getString(MIRRORS, "{}")!!)
        } catch (_: Exception) {
            JSONObject()
        }
        return o.keys().asSequence().associateWith { o.getLong(it) }.toMutableMap()
    }

    private fun saveMirrors(c: Context, m: Map<String, Long>) =
        prefs(c).edit().putString(MIRRORS, JSONObject(m as Map<*, *>).toString()).apply()

    /** Local calendars that only show someone else's (never sent back to the server). */
    fun mirrorIds(c: Context): Set<Long> = mirrors(c).values.toSet()

    // ------------------------------------------------------------ Home Assistant calendars it can change

    /** What Home Assistant lets a calendar do. */
    data class HaCaps(val record: String, val add: Boolean, val change: Boolean, val delete: Boolean) {
        val any get() = add || change || delete
    }

    private fun json(c: Context, key: String) = try {
        JSONObject(prefs(c).getString(key, "{}")!!)
    } catch (_: Exception) {
        JSONObject()
    }

    /** This phone's calendar id → what Home Assistant lets it do, for each Home Assistant calendar shown here (no file access, fine on the main thread). */
    fun haCaps(c: Context): Map<Long, HaCaps> {
        val o = json(c, HA_CAPS)
        return o.keys().asSequence().mapNotNull { k ->
            val v = o.optJSONObject(k) ?: return@mapNotNull null
            k.toLongOrNull()?.let { it to HaCaps(v.optString("r"), v.optBoolean("a"), v.optBoolean("c"), v.optBoolean("d")) }
        }.toMap()
    }

    private fun saveCaps(c: Context, local: Long, caps: HaCaps?) {
        val o = json(c, HA_CAPS)
        if (caps == null) o.remove(local.toString()) else o.put(local.toString(), JSONObject().put("r", caps.record).put("a", caps.add).put("c", caps.change).put("d", caps.delete))
        prefs(c).edit().putString(HA_CAPS, o.toString()).apply()
    }

    /** What each two-way Home Assistant calendar last looked like from the server: its record → import id → fingerprint. */
    private fun seen(c: Context): JSONObject = json(c, HA_SEEN)
    private fun saveSeen(c: Context, o: JSONObject) = prefs(c).edit().putString(HA_SEEN, o.toString()).apply()

    private fun fingerprint(e: Event) = listOf(e.startTS, e.endTS, e.getIsAllDay(), e.title, e.location, e.description).joinToString("\u0000").hashCode().toString()

    /**
     * Why this change can't be made here, or null if it can. [from] is the event's calendar before (null for a new
     * event), [to] its calendar after (null when it's being deleted). Someone else's household calendar is changed
     * on their phone; a Home Assistant calendar only as far as Home Assistant allows.
     */
    fun whyNot(c: Context, from: Long?, to: Long?): String? {
        val mirrors = mirrorIds(c)
        val caps = haCaps(c)
        fun reason(id: Long) = c.getString(if (caps.containsKey(id)) R.string.ch_ha_read_only else R.string.ch_theirs_read_only)
        if (from != null && from == to) {
            if (from in mirrors && caps[from]?.change != true) return reason(from)
            return null
        }
        if (from != null && from in mirrors && caps[from]?.delete != true) return reason(from)
        if (to != null && to in mirrors && caps[to]?.add != true) return reason(to)
        return null
    }

    /** Something was saved or deleted in the calendar with this local id (null: not known). Sends it soon if it's two-way. */
    fun changed(context: Context, calendarId: Long?) {
        if (pulling) return
        val caps = haCaps(context)
        if (if (calendarId == null) caps.values.any { it.any } else caps[calendarId]?.any == true) CalendarSync.maybeSync(context, force = true)
    }

    /**
     * Sends what was added, changed or deleted on this phone in Home Assistant calendars it can change. New events
     * are removed here once Home Assistant has them (its own copy comes back on [pull]). Call before [pull], from a
     * background thread. Problems with one event don't stop the rest; the first is thrown at the end.
     */
    fun sendHaChanges(context: Context, client: ConnectClient) {
        val caps = haCaps(context).filterValues { it.any }
        if (caps.isEmpty()) return
        val calendars = context.eventsHelper.getCalendarsSync().mapNotNull { it.id }.toSet()
        val seen = seen(context)
        var problem: Exception? = null
        fun tryIt(block: () -> Unit) {
            try {
                block()
            } catch (e: Exception) {
                if (problem == null) problem = e
            }
        }
        for ((local, cap) in caps) {
            if (local !in calendars) continue // the calendar was removed here: never take that as "delete everything"
            val known = seen.optJSONObject(cap.record)
            val events = context.eventsDB.getAllEventsWithCalendarIds(listOf(local))
            if (known == null) {
                // first look since this was turned on: just note what's there
                seen.put(cap.record, JSONObject().apply { events.filter { it.importId.startsWith(IMPORT_PREFIX) }.forEach { put(it.importId, fingerprint(it)) } })
                continue
            }
            val here = events.filter { it.importId.startsWith(IMPORT_PREFIX) && known.has(it.importId) }.associateBy { it.importId }
            for (e in here.values) {
                if (known.optString(e.importId) == fingerprint(e)) continue
                if (cap.change) tryIt {
                    call(client, "update", cap.record, e.importId.removePrefix(IMPORT_PREFIX), e)
                    known.put(e.importId, fingerprint(e))
                }
            }
            for (importId in known.keys().asSequence().toList()) {
                if (importId in here) continue
                if (cap.delete) tryIt {
                    call(client, "delete", cap.record, importId.removePrefix(IMPORT_PREFIX), null)
                    known.remove(importId)
                } else known.remove(importId) // comes back on the next pull
            }
            // added here (or put back from the recycle bin)
            for (e in events.filter { !it.importId.startsWith(IMPORT_PREFIX) || !known.has(it.importId) }) {
                if (!cap.add || e.id == null) continue
                tryIt {
                    call(client, "create", cap.record, null, e)
                    pulling = true
                    try {
                        context.eventsHelper.deleteEvent(e.id!!, deleteFromCalDAV = false, updateWidgets = false)
                    } finally {
                        pulling = false
                    }
                }
            }
        }
        saveSeen(context, seen)
        problem?.let { throw it }
    }

    private fun call(client: ConnectClient, op: String, calendar: String, id: String?, e: Event?) {
        client.call("POST", "/api/v1/ha/calendar", buildJsonObject {
            put("op", op)
            put("calendar", calendar)
            if (id != null) put("id", id)
            if (e != null) put("event", buildJsonObject {
                put("title", e.title)
                put("start", e.startTS * 1000)
                put("end", e.endTS * 1000)
                put("allDay", e.getIsAllDay())
                put("location", e.location)
                put("notes", e.description)
            })
        })
    }

    /** Gets other people's household calendars from the server. Call from a background thread. */
    fun pull(context: Context, client: ConnectClient) {
        pulling = true
        try {
            pullNow(context, client)
        } finally {
            pulling = false
        }
    }

    private fun pullNow(context: Context, client: ConnectClient) {
        val me = client.personId
        val m = mirrors(context)
        val helper = context.eventsHelper
        val seen = seen(context)
        ConnectPull(context, client, "calendar_household").pull(listOf(CalendarSync.CALENDARS, CalendarSync.EVENTS)) { changes ->
            for (ch in changes) {
                if (ch.owner == me) continue
                val data = ch.data
                val visibleToHousehold = ch.share.startsWith("household") || ch.share.startsWith("people:")
                if (ch.collection == CalendarSync.CALENDARS) {
                    val local = m[ch.id]
                    if (ch.deleted || !visibleToHousehold || data == null) {
                        if (local != null) {
                            helper.getCalendarsSync().firstOrNull { it.id == local }?.let { helper.deleteCalendars(arrayListOf(it), deleteEvents = true) }
                            m.remove(ch.id)
                            saveCaps(context, local, null)
                        }
                        seen.remove(ch.id)
                        continue
                    }
                    // calendar links are fetched by each phone itself
                    if (data["kind"]?.jsonPrimitive?.contentOrNull == "link") continue
                    val name = data["name"]?.jsonPrimitive?.contentOrNull ?: "Calendar"
                    // Home Assistant's calendars (the server reads them): named so, in the Home Assistant colour
                    val fromHa = data["kind"]?.jsonPrimitive?.contentOrNull == "ha"
                    val colour = if (fromHa) family.plenty.theme.PlentyTheme.haColour(context) else parseColour(data["color"]?.jsonPrimitive?.contentOrNull)
                    val title = if (fromHa) "$name · Home Assistant" else "$name · Household"
                    val existing = local?.let { id -> helper.getCalendarsSync().firstOrNull { it.id == id } }
                    val id = helper.insertOrUpdateCalendarSync(existing?.apply { this.title = title; color = colour } ?: CalendarEntity(null, title, colour))
                    m[ch.id] = id
                    fun can(k: String) = data[k]?.jsonPrimitive?.booleanOrNull == true
                    val caps = if (fromHa) HaCaps(ch.id, can("canAdd"), can("canChange"), can("canDelete")) else null
                    saveCaps(context, id, caps)
                    // (what's there is first noted by sendHaChanges, from this phone's own copy)
                    if (caps?.any != true) seen.remove(ch.id)
                } else {
                    val importId = IMPORT_PREFIX + ch.id
                    val old = context.eventsDB.getEventIdWithImportId(importId)
                    if (ch.deleted || data == null) {
                        if (old != null) helper.deleteEvent(old, deleteFromCalDAV = false, updateWidgets = false)
                        seen.keys().forEach { seen.optJSONObject(it)?.remove(importId) }
                        continue
                    }
                    // the event's calendar is a record from the same phone: "<phone>.<its calendar id>"
                    val calendarRecord = ch.id.substringBefore('.') + "." + (data["calendar"]?.jsonPrimitive?.contentOrNull ?: "")
                    val calendar = m[calendarRecord] ?: continue
                    val e = toEvent(data, calendar, importId)
                    e.id = old
                    helper.insertEvent(e, addToCalDAV = false, showToasts = false, enableCalendar = true, updateWidgets = false)
                    seen.optJSONObject(calendarRecord)?.put(importId, fingerprint(e))
                }
            }
            saveMirrors(context, m)
            saveSeen(context, seen)
        }
    }

    /** After leaving the server: remove other people's calendars from this phone. */
    fun forget(context: Context, client: ConnectClient) {
        val helper = context.eventsHelper
        val ids = mirrorIds(context)
        pulling = true
        try {
            helper.getCalendarsSync().filter { it.id in ids }.takeIf { it.isNotEmpty() }?.let { helper.deleteCalendars(ArrayList(it), deleteEvents = true) }
        } finally {
            pulling = false
        }
        saveMirrors(context, emptyMap())
        prefs(context).edit().remove(HA_CAPS).remove(HA_SEEN).apply()
        ConnectPull(context, client, "calendar_household").reset()
    }

    private fun parseColour(s: String?): Int = try {
        android.graphics.Color.parseColor(s ?: "#2E2A6B")
    } catch (_: Exception) {
        0xFF2E2A6B.toInt()
    }

    private fun toEvent(d: JsonObject, calendar: Long, importId: String): Event {
        fun str(k: String) = d[k]?.jsonPrimitive?.contentOrNull.orEmpty()
        val reminders = (d["reminders"] as? JsonArray)?.mapNotNull { it.jsonPrimitive.intOrNull } ?: emptyList()
        return Event(
            id = null,
            startTS = (d["start"]?.jsonPrimitive?.longOrNull ?: 0) / 1000,
            endTS = (d["end"]?.jsonPrimitive?.longOrNull ?: 0) / 1000,
            title = str("title").take(500),
            location = str("location").take(500),
            description = str("notes").take(20_000),
            reminder1Minutes = reminders.getOrElse(0) { REMINDER_OFF },
            reminder2Minutes = reminders.getOrElse(1) { REMINDER_OFF },
            reminder3Minutes = reminders.getOrElse(2) { REMINDER_OFF },
            repeatInterval = d["repeatInterval"]?.jsonPrimitive?.intOrNull ?: 0,
            repeatRule = d["repeatRule"]?.jsonPrimitive?.intOrNull ?: 0,
            repeatLimit = d["repeatLimit"]?.jsonPrimitive?.longOrNull ?: 0,
            importId = importId,
            timeZone = str("tz"),
            calendarId = calendar,
            lastUpdated = System.currentTimeMillis(),
            source = SOURCE_IMPORTED_ICS,
        ).apply {
            if (d["allDay"]?.jsonPrimitive?.booleanOrNull == true) flags = flags or org.fossify.calendar.helpers.FLAG_ALL_DAY
        }
    }
}
