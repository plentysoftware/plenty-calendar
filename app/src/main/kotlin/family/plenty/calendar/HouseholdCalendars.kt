package family.plenty.calendar

import android.content.Context
import family.plenty.connect.ConnectClient
import family.plenty.connect.ConnectPull
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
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
 */
object HouseholdCalendars {
    private const val PREFS = "plenty_calendar_household"
    private const val SHARED = "shared"
    private const val MIRRORS = "mirrors"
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

    /** Gets other people's household calendars from the server. Call from a background thread. */
    fun pull(context: Context, client: ConnectClient) {
        val me = client.personId
        val m = mirrors(context)
        val helper = context.eventsHelper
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
                        }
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
                    m[ch.id] = helper.insertOrUpdateCalendarSync(existing?.apply { this.title = title; color = colour } ?: CalendarEntity(null, title, colour))
                } else {
                    val importId = IMPORT_PREFIX + ch.id
                    val old = context.eventsDB.getEventIdWithImportId(importId)
                    if (ch.deleted || data == null) {
                        if (old != null) helper.deleteEvent(old, deleteFromCalDAV = false, updateWidgets = false)
                        continue
                    }
                    // the event's calendar is a record from the same phone: "<phone>.<its calendar id>"
                    val calendarRecord = ch.id.substringBefore('.') + "." + (data["calendar"]?.jsonPrimitive?.contentOrNull ?: "")
                    val calendar = m[calendarRecord] ?: continue
                    val e = toEvent(data, calendar, importId)
                    e.id = old
                    helper.insertEvent(e, addToCalDAV = false, showToasts = false, enableCalendar = true, updateWidgets = false)
                }
            }
            saveMirrors(context, m)
        }
    }

    /** After leaving the server: remove other people's calendars from this phone. */
    fun forget(context: Context, client: ConnectClient) {
        val helper = context.eventsHelper
        val ids = mirrorIds(context)
        helper.getCalendarsSync().filter { it.id in ids }.takeIf { it.isNotEmpty() }?.let { helper.deleteCalendars(ArrayList(it), deleteEvents = true) }
        saveMirrors(context, emptyMap())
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
