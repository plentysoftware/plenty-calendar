package org.plentysoftware.calendar

import android.content.Context
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import org.fossify.calendar.extensions.eventsDB
import org.fossify.calendar.extensions.eventsHelper
import org.fossify.calendar.extensions.updateWidgets
import org.fossify.calendar.helpers.LOCAL_CALENDAR_ID
import org.fossify.calendar.helpers.OTHER_EVENT
import org.fossify.calendar.helpers.SOURCE_SIMPLE_CALENDAR
import org.fossify.calendar.models.CalendarEntity
import org.fossify.calendar.models.Event
import org.plentysoftware.connect.Connect
import org.plentysoftware.sync.PlentySyncSource

/**
 * Sync with your other phone, or through a folder (Settings › Plenty Connect › Other ways to sync): your calendars
 * and their events and tasks, kept in step between your own phones without a server.
 *
 * Only what doesn't reach the other phone another way: calendar links come from their website, Home Assistant's and
 * other people's calendars from the server, account calendars (DAVx⁵, Google) from their account, holidays and
 * birthdays are made on each phone. On a phone joined to Plenty Connect, the calendars kept on your account go
 * through the server, so only "this phone only" ones go phone to phone; on a phone that isn't joined, all of yours do.
 * Deleting on one phone puts it in the other phone's recycle bin.
 */
object CalendarPhoneSync : PlentySyncSource {
    const val CALENDARS = "calendars"
    const val EVENTS = "events"

    override val collections = listOf(CALENDARS, EVENTS)

    /** Both phones' first calendar ("Local calendar", where new events fall back to) is one calendar, not two. */
    private const val FIRST = "local-calendar"

    /** The calendars that go phone to phone (see the top). Off the main thread. */
    private fun included(context: Context): List<CalendarEntity> {
        val links = CalendarLinks.all(context).map { it.calendarId }.toSet()
        val mirrors = HouseholdCalendars.mirrorIds(context)
        val joined = Connect.client(context).isJoined
        val local = HouseholdCalendars.localOnly(context)
        return context.eventsHelper.getCalendarsSync().filter { c ->
            val id = c.id ?: return@filter false
            !c.isSyncedCalendar() && c.type == OTHER_EVENT && id !in links && id !in mirrors && (!joined || id in local)
        }
    }

    override fun records(context: Context, collection: String): Map<String, JsonObject> {
        val calendars = included(context)
        if (collection == CALENDARS) {
            val local = HouseholdCalendars.localOnly(context)
            return calendars.associate { c ->
                c.id.toString() to buildJsonObject {
                    put("name", c.title)
                    put("color", String.format("#%06X", c.color and 0xFFFFFF))
                    put("kind", "own")
                    put("phoneOnly", c.id in local)
                }
            }
        }
        val ids = calendars.mapNotNull { it.id }.toSet()
        if (ids.isEmpty()) return emptyMap()
        return context.eventsDB.getAllEvents().filter { it.calendarId in ids && it.id != null }.associate { e ->
            e.id.toString() to eventRecord(e)
        }
    }

    /** An event as Plenty Connect keeps it, with what only phones use (a task, done or not, skipped days). */
    private fun eventRecord(e: Event): JsonObject {
        val base = CalendarSync.eventData(e, e.calendarId.toString())
        return JsonObject(base + mapOf(
            "type" to JsonPrimitive(e.type),
            "flags" to JsonPrimitive(e.flags),
            "color" to JsonPrimitive(e.color),
            "exceptions" to buildJsonArray { e.repetitionExceptions.forEach { add(JsonPrimitive(it)) } },
            "changed" to JsonPrimitive(e.lastUpdated),
        ))
    }

    override fun include(context: Context, collection: String, localId: String, data: JsonObject): Boolean = true

    override fun sharedIdOf(context: Context, collection: String, localId: String, data: JsonObject): String? =
        if (collection == CALENDARS && localId == LOCAL_CALENDAR_ID.toString()) FIRST else null

    override fun write(context: Context, collection: String, localId: String?, data: JsonObject): String? = try {
        if (collection == CALENDARS) writeCalendar(context, localId?.toLongOrNull(), data) else writeEvent(context, localId?.toLongOrNull(), data)
    } catch (_: Exception) {
        null
    }

    private fun str(d: JsonObject, k: String) = d[k]?.jsonPrimitive?.contentOrNull

    private fun colour(s: String?, fallback: Int): Int = try {
        if (s == null) fallback else android.graphics.Color.parseColor(s)
    } catch (_: Exception) {
        fallback
    }

    private fun writeCalendar(context: Context, localId: Long?, d: JsonObject): String? {
        val helper = context.eventsHelper
        val name = (str(d, "name") ?: "").ifBlank { "Calendar" }.take(200)
        val existing = localId?.let { id -> helper.getCalendarsSync().firstOrNull { it.id == id } }
        if (existing != null && (existing.isSyncedCalendar() || existing.type != OTHER_EVENT)) return null
        // a name that's taken by another calendar here: the same calendar (two phones made "Work"), not a second one
        val same = existing ?: helper.getCalendarsSync().firstOrNull { it.title == name && !it.isSyncedCalendar() && it.type == OTHER_EVENT }
        val calendar = (same ?: CalendarEntity(null, name, colour(str(d, "color"), 0xFF2E2A6B.toInt()))).apply {
            title = name
            color = colour(str(d, "color"), color)
        }
        val id = helper.insertOrUpdateCalendarSync(calendar)
        if (id <= 0) return null
        // kept on this phone only on the other phone: the same here when this phone is joined (it isn't sent to the server)
        if (Connect.client(context).isJoined) HouseholdCalendars.setLocalOnly(context, id, d["phoneOnly"]?.jsonPrimitive?.booleanOrNull != false)
        return id.toString()
    }

    private fun writeEvent(context: Context, localId: Long?, d: JsonObject): String? {
        val calendar = str(d, "calendar")?.toLongOrNull() ?: return null
        if (included(context).none { it.id == calendar }) return null
        val old = localId?.let { context.eventsDB.getEventOrTaskWithId(it) }
        val e = HouseholdCalendars.toEvent(d, calendar, old?.importId ?: "").apply {
            type = d["type"]?.jsonPrimitive?.intOrNull ?: type
            flags = d["flags"]?.jsonPrimitive?.intOrNull ?: flags
            color = d["color"]?.jsonPrimitive?.intOrNull ?: 0
            repetitionExceptions = (d["exceptions"] as? JsonArray)?.mapNotNull { it.jsonPrimitive.contentOrNull }?.filter { it.length == 8 && it.all(Char::isDigit) }.orEmpty()
            lastUpdated = d["changed"]?.jsonPrimitive?.longOrNull ?: System.currentTimeMillis()
            source = old?.source ?: SOURCE_SIMPLE_CALENDAR
            id = old?.id
        }
        if (e.startTS > e.endTS) e.endTS = e.startTS
        var newId = 0L
        context.eventsHelper.insertEvent(e, addToCalDAV = false, showToasts = false, enableCalendar = false, updateWidgets = false) { newId = it }
        return newId.takeIf { it > 0 }?.toString()
    }

    override fun delete(context: Context, collection: String, localId: String) {
        val id = localId.toLongOrNull() ?: return
        if (collection == CALENDARS) {
            // the first calendar stays (new events fall back to it): only its events go
            val c = context.eventsHelper.getCalendarsSync().firstOrNull { it.id == id } ?: return
            if (id == LOCAL_CALENDAR_ID) return
            CalendarDelete.deleteHere(context, c)
        } else {
            if (context.eventsDB.getEventOrTaskWithId(id) == null) return
            CalendarBin.keep(context, listOf(id))
            context.eventsHelper.deleteEvent(id, deleteFromCalDAV = false, updateWidgets = false)
        }
    }

    override fun synced(context: Context, changed: Int) {
        context.updateWidgets()
    }
}
