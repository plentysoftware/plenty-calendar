package org.plentysoftware.calendar

import android.content.Context
import org.plentysoftware.connect.ConnectClient
import org.plentysoftware.connect.ConnectPull
import org.plentysoftware.connect.ConnectRestore
import org.plentysoftware.share.Sharing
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
import org.fossify.calendar.extensions.updateWidgets
import org.fossify.calendar.helpers.REMINDER_OFF
import org.fossify.calendar.helpers.SOURCE_IMPORTED_ICS
import org.fossify.calendar.models.CalendarEntity
import org.fossify.calendar.models.Event
import org.json.JSONObject

/**
 * Your calendars on Plenty Connect, both ways (0.7).
 *
 * Each calendar made on this phone is on your account (backed up, and on your other phones), unless you keep it on
 * this phone only. You can share it with everyone in the household or just some people, each able to edit (add,
 * change and delete events) or only view; you stay its owner. Calendars shared with you, the household's, your own
 * from your other phones, and Home Assistant's show here as calendars of their own ("mirrors"), named after whose
 * they are. Events go both ways in every calendar you can edit; the last change wins (the server keeps the one it
 * replaced). Changes someone else makes in your calendars come back to this phone.
 *
 * Home Assistant's calendars change only as far as Home Assistant allows ([sendHaChanges]).
 */
object HouseholdCalendars {
    private const val PREFS = "plenty_calendar_household"
    private const val SHARED = "shared"
    private const val SHARES = "shares"
    private const val LOCAL_ONLY = "local_only"
    private const val MIRRORS = "mirrors"
    private const val HA_CAPS = "ha_caps"
    private const val HA_SEEN = "ha_seen"
    private const val HOUSE_CAPS = "house_caps"
    private const val HOUSE_SEEN = "house_seen"
    private const val EVENTS_SEEN = "events_seen"
    private const val SERVER_COLOURS = "server_colours"
    private const val ALL_DAY_V10 = "all_day_utc_v10"

    /** True while [pull] writes the server's copy, so those writes aren't sent back. */
    @Volatile
    var pulling = false
        private set
    const val IMPORT_PREFIX = "plenty-connect:"

    private fun prefs(c: Context) = c.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    // ------------------------------------------------------------ your own calendars: where they're kept, who sees them

    /** Who one of your own calendars is shared with ("private" if nobody). */
    fun shareOf(c: Context, id: Long): String {
        shares(c)[id.toString()]?.let { return it }
        // 0.6 kept a set of calendars shared with the household, view only
        return if (prefs(c).getStringSet(SHARED, emptySet())!!.contains(id.toString())) "household:view" else Sharing.PRIVATE
    }

    /** Who each of your calendars is shared with, read once (for listing many calendars). */
    fun allShares(c: Context): Map<Long, String> {
        val out = HashMap<Long, String>()
        prefs(c).getStringSet(SHARED, emptySet())!!.forEach { id -> id.toLongOrNull()?.let { out[it] = "household:view" } }
        shares(c).forEach { (id, share) -> id.toLongOrNull()?.let { out[it] = share } }
        return out
    }

    private fun shares(c: Context): Map<String, String> {
        val o = json(c, SHARES)
        return o.keys().asSequence().associateWith { o.optString(it, Sharing.PRIVATE) }
    }

    fun setShare(c: Context, id: Long, share: String) {
        val o = json(c, SHARES)
        o.put(id.toString(), share)
        val old = prefs(c).getStringSet(SHARED, emptySet())!!.toMutableSet().apply { remove(id.toString()) }
        prefs(c).edit().putString(SHARES, o.toString()).putStringSet(SHARED, old).apply()
    }

    /** A deleted calendar: forget who it was shared with and where it was kept, so a new one with its id starts clean. */
    fun forgetCalendar(c: Context, id: Long) {
        val o = json(c, SHARES)
        o.remove(id.toString())
        val shared = prefs(c).getStringSet(SHARED, emptySet())!!.toMutableSet().apply { remove(id.toString()) }
        val local = prefs(c).getStringSet(LOCAL_ONLY, emptySet())!!.toMutableSet().apply { remove(id.toString()) }
        prefs(c).edit().putString(SHARES, o.toString()).putStringSet(SHARED, shared).putStringSet(LOCAL_ONLY, local).apply()
    }

    /** A calendar from the server that's gone (removed here first, its delete comes down later): forget what it was. */
    fun forgetServerCalendar(c: Context, record: String) {
        val m = mirrors(c)
        val local = m.remove(record) ?: return
        saveMirrors(c, m)
        saveCaps(c, local, null)
        saveHouseCaps(c, local, null)
    }

    /** Calendars kept on this phone only: never sent to the server. */
    fun localOnly(c: Context): Set<Long> = prefs(c).getStringSet(LOCAL_ONLY, emptySet())!!.mapNotNull { it.toLongOrNull() }.toSet()

    fun setLocalOnly(c: Context, id: Long, on: Boolean) {
        val now = prefs(c).getStringSet(LOCAL_ONLY, emptySet())!!.toMutableSet()
        if (on) now.add(id.toString()) else now.remove(id.toString())
        prefs(c).edit().putStringSet(LOCAL_ONLY, now).apply()
    }

    /** How many of these calendars (already read from the database, which can't be read on the main thread) you share. */
    fun sharedCount(c: Context, calendars: List<CalendarEntity>): Int {
        val mirrors = mirrorIds(c)
        return calendars.mapNotNull { it.id }.filter { it !in mirrors }.count { Sharing.isShared(shareOf(c, it)) }
    }

    /** This phone's own calendars that go to the server: not other people's, not accounts' (DAVx⁵), not links, not this-phone-only. */
    fun ownCalendars(c: Context): List<CalendarEntity> {
        val links = CalendarLinks.all(c).map { it.calendarId }.toSet()
        val mirrors = mirrorIds(c)
        val local = localOnly(c)
        return c.eventsHelper.getCalendarsSync().filter { !it.isSyncedCalendar() && it.id != null && it.id !in links && it.id !in mirrors && it.id !in local }
    }

    /** The server's record for one of this phone's calendars ("<this phone>.<its id>", as Plenty Connect names them). */
    fun ownRecord(client: ConnectClient, localId: Long) = prefix(client)?.let { it + localId }

    private fun prefix(client: ConnectClient) = client.deviceId?.take(12)?.let { "$it." }

    /** The server's record id of a calendar shown here: yours from this phone, or a mirror. */
    fun recordOf(c: Context, client: ConnectClient, localId: Long): String? =
        mirrors(c).entries.firstOrNull { it.value == localId }?.key ?: if (localId !in localOnly(c)) ownRecord(client, localId) else null

    /** The server's record id → this phone's calendar showing it. */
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

    /** Local calendars that show one from the server (someone else's, the household's, yours from another phone). */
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

    private fun haParts(e: Event): List<Any?> = listOf(e.startTS, e.endTS, e.getIsAllDay(), e.title, e.location, e.description)
    private fun fingerprint(e: Event) = EventPrint.of(haParts(e))
    /** Whether [stored] (made now, or the shorter way before 0.8.2) is still what [e] looks like. */
    private fun sameAs(stored: String, e: Event) = EventPrint.matches(stored, haParts(e))

    // ------------------------------------------------------------ calendars from the server: whose, and can you edit them

    /** A calendar shown here from the server: its record, who owns it ("" for you), how it's shared, and whether you can edit it. */
    data class HouseCaps(val record: String, val share: String, val edit: Boolean, val owner: String = "", val kind: String = "", val refresh: String = "")

    fun houseCaps(c: Context): Map<Long, HouseCaps> {
        val o = json(c, HOUSE_CAPS)
        return o.keys().asSequence().mapNotNull { k ->
            val v = o.optJSONObject(k) ?: return@mapNotNull null
            k.toLongOrNull()?.let { it to HouseCaps(v.optString("r"), v.optString("s"), v.optBoolean("e"), v.optString("o"), v.optString("k"), v.optString("f")) }
        }.toMap()
    }

    private fun saveHouseCaps(c: Context, local: Long, caps: HouseCaps?) {
        val o = json(c, HOUSE_CAPS)
        if (caps == null) o.remove(local.toString()) else o.put(local.toString(), JSONObject().put("r", caps.record).put("s", caps.share).put("e", caps.edit).put("o", caps.owner).put("k", caps.kind).put("f", caps.refresh))
        prefs(c).edit().putString(HOUSE_CAPS, o.toString()).apply()
    }

    /** Whether you're an admin on the server (admins can change every household calendar). From the last sync. */
    fun isAdmin(c: Context) = prefs(c).getBoolean("admin", false)

    /**
     * What the server's hello said: whether you're an admin, and what the server can do ([has]). Servers say what they
     * can do in `features` (0.20.0): the app never guesses from a version number.
     */
    fun learnHello(c: Context, hello: JsonObject) {
        val admin = ((hello["you"] as? JsonObject)?.get("person") as? JsonObject)?.get("admin")?.jsonPrimitive?.booleanOrNull == true
        val features = (hello["features"] as? JsonArray)?.mapNotNull { (it as? kotlinx.serialization.json.JsonPrimitive)?.contentOrNull }?.toSet().orEmpty()
        prefs(c).edit().putBoolean("admin", admin).putStringSet(FEATURES, features).apply()
    }

    private const val FEATURES = "server_features"

    /** Whether the server said (at the last sync) it can do [feature]: "links", "feed-expiry", "container-delete"… */
    fun has(c: Context, feature: String) = prefs(c).getStringSet(FEATURES, emptySet())!!.contains(feature)

    /** Server features this app uses. */
    const val LINKS = "links"
    const val FEED_EXPIRY = "feed-expiry"

    /** A calendar link on the server that you can change or remove: one you added, or the household's when you're an admin. */
    fun ownsServerLink(c: Context, cap: HouseCaps?): Boolean {
        if (cap == null || cap.kind != "link") return false
        val me = org.plentysoftware.connect.Connect.client(c).personId
        return (me != null && cap.owner == me) || (cap.owner == "household" && isAdmin(c))
    }

    /**
     * Why this change can't be made here, or null if it can. [from] is the event's calendar before (null for a new
     * event), [to] its calendar after (null when it's being deleted). A calendar shared with you to view only can't be
     * changed; a Home Assistant calendar only as far as Home Assistant allows.
     */
    fun whyNot(c: Context, from: Long?, to: Long?): String? {
        val mirrors = mirrorIds(c)
        val caps = haCaps(c)
        val house = houseCaps(c).filterValues { it.edit }.keys
        fun reason(id: Long) = c.getString(if (caps.containsKey(id)) R.string.ch_ha_read_only else R.string.ch_theirs_read_only)
        if (from != null && from == to) {
            if (from in mirrors && from !in house && caps[from]?.change != true) return reason(from)
            return null
        }
        if (from != null && from in mirrors && from !in house && caps[from]?.delete != true) return reason(from)
        if (to != null && to in mirrors && to !in house && caps[to]?.add != true) return reason(to)
        return null
    }

    /** Something was saved or deleted in the calendar with this local id (null: not known). Sends it a few seconds later. */
    fun changed(context: Context, calendarId: Long?) {
        if (pulling) return
        // your other phone too, if one is paired (or a sync folder is set up): nothing happens otherwise
        org.plentysoftware.sync.PlentySync.soon(context)
        if (calendarId != null && calendarId in localOnly(context)) return
        org.plentysoftware.connect.ConnectSync.soon(context, 3)
    }

    // ------------------------------------------------------------ events, both ways

    /** Everything about an event that's synced (so a change to any of it is noticed). */
    private fun fpParts(e: Event): List<Any?> = listOf(
        e.startTS, e.endTS, e.getIsAllDay(), e.title, e.location, e.description, e.timeZone, e.repeatInterval, e.repeatRule, e.repeatLimit,
        e.reminder1Minutes, e.reminder2Minutes, e.reminder3Minutes,
    )
    private fun fp(e: Event) = EventPrint.of(fpParts(e))
    /** Whether [stored] (made now, or the shorter way before 0.8.2) is still what [e] looks like. */
    private fun fpSame(stored: String, e: Event) = EventPrint.matches(stored, fpParts(e))

    /** A calendar whose events go both ways: [local] here, [record] on the server. */
    private class Target(val local: Long, val record: String, val own: Boolean, val share: String?, val household: Boolean)

    private fun targets(context: Context, client: ConnectClient): List<Target> {
        val pre = prefix(client) ?: return emptyList()
        val own = ownCalendars(context).map { Target(it.id!!, pre + it.id, true, shareOf(context, it.id!!), false) }
        val mirrorsYouEdit = houseCaps(context).filterValues { it.edit }.map { (local, cap) -> Target(local, cap.record, false, null, cap.owner == "household") }
        return own + mirrorsYouEdit
    }

    /** The server's id for an event here, or null if it hasn't one yet (new in someone else's calendar). */
    private fun ridOf(e: Event, t: Target, pre: String): String? = when {
        e.importId.startsWith(IMPORT_PREFIX) -> e.importId.removePrefix(IMPORT_PREFIX)
        t.own && e.id != null -> pre + e.id
        else -> null
    }

    /**
     * Sends what was added, changed or deleted here in your calendars and the ones shared with you that you can edit.
     * Call before [pull], from a background thread.
     */
    fun sendEvents(context: Context, client: ConnectClient): List<Pair<String, String>> {
        val pre = prefix(client) ?: return emptyList()
        val targets = targets(context, client)
        if (targets.isEmpty()) return emptyList()
        val calendars = context.eventsHelper.getCalendarsSync().mapNotNull { it.id }.toSet()
        val seen = json(context, EVENTS_SEEN)
        // 0.10: all-day days go to the server as midnight UTC. Your own all-day events sent before then (as this
        // phone's midnight, a day early on the server's .ics in Australia) go once more, the new way.
        val resendAllDay = !prefs(context).getBoolean(ALL_DAY_V10, false)
        val changes = ArrayList<JsonObject>()
        val results = ArrayList<(JsonObject) -> Unit>()
        // each change's event title, beside its result: to say which ones the server didn't keep
        val titles = ArrayList<String>()
        val after = ArrayList<() -> Unit>()
        for (t in targets) {
            if (t.local !in calendars) continue // removed here: never take that as "delete everything"
            val known = seen.optJSONObject(t.record) ?: JSONObject().also { seen.put(t.record, it) }
            val events = context.eventsDB.getAllEventsWithCalendarIds(listOf(t.local))
            val present = HashSet<String>()
            for (e in events) {
                val rid = ridOf(e, t, pre)
                if (rid == null) {
                    // new in a calendar shared with you: it gets an id of its own
                    val eid = e.id ?: continue
                    val id = "ev_" + java.util.UUID.randomUUID().toString().replace("-", "").take(18)
                    changes.add(eventChange(id, 0, t, e))
                    titles.add(e.title)
                    results.add { r ->
                        if (r.ok()) {
                            known.put(id, fp(e) + "|" + r.rev())
                            after.add {
                                e.importId = IMPORT_PREFIX + id
                                e.id = eid
                                context.eventsDB.insertOrUpdate(e)
                            }
                        }
                    }
                    continue
                }
                present.add(rid)
                val k = known.optString(rid)
                if (k.isNotEmpty() && fpSame(k.substringBefore('|'), e) && !(resendAllDay && t.own && e.getIsAllDay())) {
                    known.put(rid, fp(e) + "|" + k.substringAfter('|', "0")) // swapped quietly, nothing re-sent
                    continue
                }
                changes.add(eventChange(rid, k.substringAfter('|', "0").toLongOrNull() ?: 0, t, e))
                titles.add(e.title)
                results.add { r -> if (r.ok()) known.put(rid, fp(e) + "|" + r.rev()) }
            }
            for (rid in known.keys().asSequence().toList()) {
                if (rid in present) continue
                changes.add(buildJsonObject {
                    put("c", CalendarSync.EVENTS); put("id", rid); put("base", known.optString(rid).substringAfter('|', "0").toLongOrNull() ?: 0); put("deleted", true)
                })
                titles.add("")
                results.add { known.remove(rid) }
            }
        }
        if (changes.isEmpty()) {
            if (resendAllDay) prefs(context).edit().putBoolean(ALL_DAY_V10, true).apply()
            return emptyList()
        }
        val refused = ArrayList<Pair<String, String>>()
        changes.chunked(400).forEachIndexed { n, batch ->
            val answer = client.call("POST", "/api/v1/sync", buildJsonObject {
                put("lastWins", true)
                put("changes", JsonArray(batch))
            }) as JsonObject
            (answer["results"] as? JsonArray)?.forEachIndexed { i, e ->
                val r = e as? JsonObject ?: return@forEachIndexed
                val k = n * 400 + i
                results.getOrNull(k)?.invoke(r)
                // not kept (your space is full, too big...): said by name; it goes again next time
                val id = (batch.getOrNull(i)?.get("id") as? kotlinx.serialization.json.JsonPrimitive)?.content ?: return@forEachIndexed
                org.plentysoftware.connect.ConnectProblem.of(r, id, CalendarSync.EVENTS, "")?.let { p -> refused += titles.getOrElse(k) { "" } to p.words }
            }
        }
        pulling = true
        try {
            after.forEach { it() }
        } finally {
            pulling = false
        }
        prefs(context).edit().putString(EVENTS_SEEN, seen.toString()).putBoolean(ALL_DAY_V10, true).apply()
        return refused
    }

    private fun JsonObject.ok() = this["ok"]?.jsonPrimitive?.booleanOrNull == true
    private fun JsonObject.rev() = this["rev"]?.jsonPrimitive?.longOrNull ?: 0

    private fun eventChange(id: String, base: Long, t: Target, e: Event) = buildJsonObject {
        put("c", CalendarSync.EVENTS)
        put("id", id)
        put("base", base)
        if (t.household) put("owner", "household") // the household's, when you can change its calendar
        // an event is shared the way its calendar is (the server sees to that too)
        t.share?.let { put("share", it) }
        put("data", CalendarSync.eventData(e, t.record))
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
                if (sameAs(known.optString(e.importId), e)) {
                    known.put(e.importId, fingerprint(e)) // an older, shorter fingerprint is swapped quietly, nothing re-sent
                    continue
                }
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
                val allDay = e.getIsAllDay()
                put("start", if (allDay) allDayToWire(e.startTS) else e.startTS * 1000)
                put("end", if (allDay) maxOf(allDayToWire(e.endTS), allDayToWire(e.startTS)) else e.endTS * 1000)
                put("allDay", allDay)
                put("location", e.location)
                put("notes", e.description)
            })
        })
    }

    /** Gets calendars and events from the server: shared with you, the household's, and yours from your other phones. Call from a background thread. */
    fun pull(context: Context, client: ConnectClient) {
        pulling = true
        try {
            pullNow(context, client)
        } finally {
            pulling = false
        }
    }

    private fun pullNow(context: Context, client: ConnectClient) {
        // 0.7 takes everything from the start once: your own events from your other phones, and ones others added
        // 0.8 too: the household's calendar links (skipped before) come down
        if (!prefs(context).getBoolean("pulled_v08", false)) {
            ConnectPull(context, client, "calendar_household").reset()
            prefs(context).edit().putBoolean("pulled_v07", true).putBoolean("pulled_v08", true).apply()
        }
        val me = client.personId
        val pre = prefix(client) ?: return
        val names = client.people.toMap()
        val m = mirrors(context)
        val helper = context.eventsHelper
        val seen = seen(context)
        val eventsSeen = json(context, EVENTS_SEEN)
        val serverColours = json(context, SERVER_COLOURS)
        val own = ownCalendars(context).mapNotNull { it.id }.toSet()
        // "<this phone>.<id>" for one of this phone's calendars: that calendar
        fun ownLocal(record: String): Long? = if (record.startsWith(pre)) record.removePrefix(pre).toLongOrNull()?.takeIf { it in own } else null
        ConnectPull(context, client, "calendar_household").pull(listOf(CalendarSync.CALENDARS, CalendarSync.EVENTS)) { changes ->
            for (ch in changes) {
                val data = ch.data
                val mine = ch.owner == me
                if (ch.collection == CalendarSync.CALENDARS) {
                    // this phone's own calendars are made here
                    if (mine && ch.id.startsWith(pre)) continue
                    val local = m[ch.id]
                    if (ch.deleted || data == null) {
                        if (local != null) {
                            helper.getCalendarsSync().firstOrNull { it.id == local }?.let { helper.deleteCalendars(arrayListOf(it), deleteEvents = true) }
                            m.remove(ch.id)
                            saveCaps(context, local, null)
                            saveHouseCaps(context, local, null)
                        }
                        seen.remove(ch.id)
                        eventsSeen.remove(ch.id)
                        continue
                    }
                    // a calendar link the server fetches (added on its web page): view only, its events come from the server
                    val isLink = data["kind"]?.jsonPrimitive?.contentOrNull == "link"
                    val name = data["name"]?.jsonPrimitive?.contentOrNull ?: "Calendar"
                    // Home Assistant's calendars (the server reads them): named so, in the Home Assistant colour
                    val fromHa = data["kind"]?.jsonPrimitive?.contentOrNull == "ha"
                    val colour = if (fromHa) org.plentysoftware.theme.PlentyTheme.haColour(context) else parseColour(data["color"]?.jsonPrimitive?.contentOrNull)
                    val title = when {
                        fromHa -> "$name · Home Assistant"
                        isLink && ch.owner == "household" -> "$name · " + context.getString(R.string.cs_the_household_name)
                        mine -> "$name · " + context.getString(R.string.cs_other_phone_suffix) // yours, from another of your phones
                        ch.owner == "household" -> "$name · " + context.getString(R.string.cs_the_household_name)
                        else -> "$name · ${names[ch.owner] ?: context.getString(org.fossify.commons.R.string.plenty_share_someone)}"
                    }
                    val existing = local?.let { id -> helper.getCalendarsSync().firstOrNull { it.id == id } }
                    // your own colour for it stays: the owner's colour is only where it starts (and follows changes on
                    // the server until you pick your own)
                    val lastServer = serverColours.optInt(ch.id, colour)
                    val keep = existing != null && existing.color != lastServer
                    val id = helper.insertOrUpdateCalendarSync(existing?.apply { this.title = title; if (!keep) color = colour } ?: CalendarEntity(null, title, colour))
                    serverColours.put(ch.id, colour)
                    m[ch.id] = id
                    if (!fromHa) {
                        val edit = !isLink && (mine || (ch.owner == "household" && isAdmin(context)) || Sharing.canEdit(ch.share, ch.owner, me))
                        saveHouseCaps(context, id, HouseCaps(ch.id, ch.share, edit, if (mine && !isLink) "" else ch.owner, if (isLink) "link" else "",
                            if (isLink) data["refresh"]?.jsonPrimitive?.contentOrNull.orEmpty() else ""))
                    } else saveHouseCaps(context, id, null)
                    fun can(k: String) = data[k]?.jsonPrimitive?.booleanOrNull == true
                    val caps = if (fromHa) HaCaps(ch.id, can("canAdd"), can("canChange"), can("canDelete")) else null
                    saveCaps(context, id, caps)
                    // (what's there is first noted by sendHaChanges, from this phone's own copy)
                    if (caps?.any != true) seen.remove(ch.id)
                } else {
                    val rid = ch.id
                    // an event made on this phone (its own id after "<this phone>.") or one that came from the server
                    val ownId = if (rid.startsWith(pre)) rid.removePrefix(pre).toLongOrNull() else null
                    val importId = IMPORT_PREFIX + rid
                    val oldId = ownId?.takeIf { context.eventsDB.getEventWithId(it) != null } ?: context.eventsDB.getEventIdWithImportId(importId)
                    if (ch.deleted || data == null) {
                        if (oldId != null) helper.deleteEvent(oldId, deleteFromCalDAV = false, updateWidgets = false)
                        seen.keys().forEach { seen.optJSONObject(it)?.remove(importId) }
                        eventsSeen.keys().forEach { eventsSeen.optJSONObject(it)?.remove(rid) }
                        continue
                    }
                    // its calendar: a record id, or (from 0.6 phones) "<phone>.<its calendar id>" written short
                    val named = data["calendar"]?.jsonPrimitive?.contentOrNull ?: ""
                    val record = if (m.containsKey(named) || named.contains('.')) named else rid.substringBefore('.') + "." + named
                    val calendar = m[record] ?: ownLocal(record) ?: continue
                    val known = eventsSeen.optJSONObject(record) ?: JSONObject().also { eventsSeen.put(record, it) }
                    val old = oldId?.let { context.eventsDB.getEventWithId(it) }
                    // changed here and not sent yet: this phone's change goes up next (the last change wins)
                    val k = known.optString(rid)
                    if (old != null && k.isNotEmpty() && !fpSame(k.substringBefore('|'), old)) continue
                    val e = toEvent(data, calendar, if (ownId != null && old != null) old.importId else importId)
                    if (old != null) {
                        e.id = old.id
                        e.source = old.source
                        e.color = old.color
                        e.repetitionExceptions = old.repetitionExceptions
                    }
                    if (old == null || fp(old) != fp(e) || old.calendarId != e.calendarId) {
                        helper.insertEvent(e, addToCalDAV = false, showToasts = false, enableCalendar = true, updateWidgets = false)
                    }
                    known.put(rid, fp(e) + "|" + ch.rev)
                    // Home Assistant's two-way calendars keep their own record of what they looked like
                    seen.optJSONObject(record)?.put(importId, fingerprint(e))
                }
            }
            saveMirrors(context, m)
            saveSeen(context, seen)
            prefs(context).edit().putString(EVENTS_SEEN, eventsSeen.toString()).putString(SERVER_COLOURS, serverColours.toString()).apply()
        }
    }

    // ------------------------------------------------------------ your own things back (Plenty Connect 0.11)

    /**
     * Takes back your calendars and events from an old install of this app (a reinstall, the new app ID) or an old
     * phone of yours that's off the server, and puts them on this phone as your own again. Runs at the start of each
     * sync, before anything is sent; does nothing when there's nothing to take back. Never deletes or overwrites
     * anything: a calendar with the same name here (the "Local calendar" made at first start) and an event that's
     * already here (same calendar, title and times) are used instead of making a copy. From a background thread.
     */
    fun restore(context: Context, client: ConnectClient): ConnectRestore.Result {
        val r = Restorer(context, client)
        pulling = true
        try {
            return ConnectRestore.run(context, client, r)
        } finally {
            pulling = false
            r.save()
        }
    }

    private class Restorer(val c: Context, val client: ConnectClient) : ConnectRestore.App {
        override val collections = listOf(CalendarSync.CALENDARS, CalendarSync.EVENTS)
        private val pre = client.prefix.orEmpty()
        private val helper = c.eventsHelper

        /** What was made new here (only these may be taken back by [discard]): "c<id>" or "e<id>". */
        private val made = HashSet<String>()

        /** A restored calendar's record (old and new) → its calendar here. */
        private val calendarOf = HashMap<String, Long>()

        /** Events already in each calendar, by what they are (so nothing is made twice). */
        private val eventsIn = HashMap<Long, HashMap<String, Long>>()
        private val eventsSeen = json(c, EVENTS_SEEN)
        private var seenChanged = false

        private fun str(d: JsonObject?, k: String) = d?.get(k)?.jsonPrimitive?.contentOrNull

        private fun ownHere(): List<CalendarEntity> {
            val links = CalendarLinks.all(c).map { it.calendarId }.toSet()
            val mirrors = mirrorIds(c)
            val local = localOnly(c)
            return helper.getCalendarsSync().filter { !it.isSyncedCalendar() && it.id != null && it.id !in links && it.id !in mirrors && it.id !in local }
        }

        private fun what(e: Event) = listOf(e.title, e.startTS, e.endTS, e.getIsAllDay()).joinToString("\u0001")

        private fun index(calendar: Long) = eventsIn.getOrPut(calendar) {
            HashMap<String, Long>().also { m -> c.eventsDB.getAllEventsWithCalendarIds(listOf(calendar)).forEach { e -> e.id?.let { m.putIfAbsent(what(e), it) } } }
        }

        override fun isHere(change: org.plentysoftware.connect.ConnectPull.Change, localId: String): Boolean {
            val id = localId.toLongOrNull() ?: return true // not a name this app gives: leave it alone
            return if (change.collection == CalendarSync.CALENDARS) {
                // the same calendar, not another one that was given the same number by this install
                helper.getCalendarsSync().any { it.id == id && it.title == str(change.data, "name") }
            } else {
                if (eventsSeen.keys().asSequence().any { eventsSeen.optJSONObject(it)?.has(change.id) == true }) return true // sent by this install
                val e = c.eventsDB.getEventWithId(id) ?: return false
                e.title == str(change.data, "title") && e.startTS == fromWire(change.data, "start", false)
            }
        }

        override fun restore(change: org.plentysoftware.connect.ConnectPull.Change): String? {
            val d = change.data ?: return null
            return if (change.collection == CalendarSync.CALENDARS) calendar(change, d) else event(change, d)
        }

        private fun calendar(change: org.plentysoftware.connect.ConnectPull.Change, d: JsonObject): String? {
            val kind = str(d, "kind")
            if (kind != null && kind != "own") return null // links and Home Assistant's come from the server as they are
            val name = (str(d, "name") ?: "").ifBlank { "Calendar" }.take(200)
            val same = ownHere().firstOrNull { it.title == name }
            val id = same?.id ?: helper.insertOrUpdateCalendarSync(CalendarEntity(null, name, parseColour(str(d, "color")))).also { made.add("c$it") }
            // who it was shared with comes back too (unless it's shared some way here already)
            if (Sharing.isShared(change.share) && !Sharing.isShared(shareOf(c, id))) setShare(c, id, change.share)
            calendarOf[change.id] = id
            calendarOf[pre + id] = id
            return id.toString()
        }

        private fun event(change: org.plentysoftware.connect.ConnectPull.Change, d: JsonObject): String? {
            val ref = str(d, "calendar") ?: return null
            val calendar = calendarOf[ref]
                ?: ConnectRestore.localIdOf(client, ref)?.toLongOrNull()
                // a 0.6 phone wrote its calendar's own number only
                ?: (if (!ref.contains('.')) calendarOf[change.id.substringBefore('.') + "." + ref] else null)
                ?: return null
            if (ownHere().none { it.id == calendar }) return null
            val e = toEvent(d, calendar, "").apply { source = org.fossify.calendar.helpers.SOURCE_SIMPLE_CALENDAR }
            val index = index(calendar)
            index[what(e)]?.let { return it.toString() } // already here: the two become one
            helper.insertEvent(e, addToCalDAV = false, showToasts = false, enableCalendar = true, updateWidgets = false)
            val id = e.id ?: return null
            made.add("e$id")
            index[what(e)] = id
            // noted as on the server (it is, once moved), so it isn't sent again as new
            val record = pre + calendar
            (eventsSeen.optJSONObject(record) ?: JSONObject().also { eventsSeen.put(record, it) }).put(pre + id, fp(e) + "|" + change.rev)
            seenChanged = true
            return id.toString()
        }

        override fun discard(change: org.plentysoftware.connect.ConnectPull.Change, localId: String) {
            val id = localId.toLongOrNull() ?: return
            if (change.collection == CalendarSync.CALENDARS) {
                calendarOf.entries.removeAll { it.key == change.id }
                if (made.remove("c$id")) {
                    calendarOf.entries.removeAll { it.value == id }
                    helper.getCalendarsSync().firstOrNull { it.id == id }?.let { helper.deleteCalendars(arrayListOf(it), deleteEvents = false) }
                }
            } else if (made.remove("e$id")) {
                helper.deleteEvent(id, deleteFromCalDAV = false, updateWidgets = false)
                eventsIn.values.forEach { m -> m.entries.removeAll { it.value == id } }
                eventsSeen.keys().forEach { eventsSeen.optJSONObject(it)?.remove(pre + id) }
                seenChanged = true
            }
        }

        fun save() {
            if (seenChanged) prefs(c).edit().putString(EVENTS_SEEN, eventsSeen.toString()).apply()
            if (made.isNotEmpty()) c.updateWidgets()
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
        prefs(context).edit().remove(HA_CAPS).remove(HA_SEEN).remove(HOUSE_CAPS).remove(HOUSE_SEEN).remove(SERVER_COLOURS).remove(EVENTS_SEEN).apply()
        ConnectPull(context, client, "calendar_household").reset()
    }

    private fun parseColour(s: String?): Int = try {
        android.graphics.Color.parseColor(s ?: "#2E2A6B")
    } catch (_: Exception) {
        0xFF2E2A6B.toInt()
    }

    // ------------------------------------------------------------ all-day days on the server (see AllDay)

    fun allDayToWire(ts: Long): Long = AllDay.toWire(ts)

    /** A time from the server ([key] in [d]) as this phone keeps it, in seconds. */
    private fun fromWire(d: JsonObject?, key: String, end: Boolean): Long {
        val ms = d?.get(key)?.jsonPrimitive?.longOrNull ?: 0
        if (d?.get("allDay")?.jsonPrimitive?.booleanOrNull != true) return ms / 1000
        return AllDay.fromWire(ms, d["tz"]?.jsonPrimitive?.contentOrNull, end)
    }

    /** An event from its record (Plenty Connect's, or another phone's: [CalendarPhoneSync]), in [calendar] here. */
    internal fun toEvent(d: JsonObject, calendar: Long, importId: String): Event {
        fun str(k: String) = d[k]?.jsonPrimitive?.contentOrNull.orEmpty()
        val reminders = (d["reminders"] as? JsonArray)?.mapNotNull { it.jsonPrimitive.intOrNull } ?: emptyList()
        val allDay = d["allDay"]?.jsonPrimitive?.booleanOrNull == true
        return Event(
            id = null,
            startTS = fromWire(d, "start", false),
            endTS = fromWire(d, "end", true).let { if (allDay) maxOf(it, fromWire(d, "start", false)) else it },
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
