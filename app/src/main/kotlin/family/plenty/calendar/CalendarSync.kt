package family.plenty.calendar

import android.content.Context
import family.plenty.connect.Connect
import family.plenty.connect.ConnectPush
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.fossify.calendar.extensions.eventsDB
import org.fossify.calendar.extensions.eventsHelper
import org.fossify.calendar.helpers.REMINDER_OFF
import org.fossify.commons.helpers.ensureBackgroundThread
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Sends this phone's own calendars and their events to Plenty Connect (only what changed), so the household
 * server has them; its web page shows and downloads them. Calendars from accounts (DAVx⁵, Google) sync
 * through their own apps, and calendar links are fetched by each phone, so neither is sent.
 */
object CalendarSync {
    const val CALENDARS = "calendars"
    const val EVENTS = "events"
    private const val EVERY = 15 * 60 * 1000L
    private val running = AtomicBoolean(false)
    private val again = AtomicBoolean(false)

    /** An event as the server keeps it ([calendar]: its calendar's record id, or this phone's own calendar id). */
    fun eventData(e: org.fossify.calendar.models.Event, calendar: String) = buildJsonObject {
        put("calendar", calendar)
        put("title", e.title)
        put("start", e.startTS * 1000)
        put("end", e.endTS * 1000)
        put("allDay", e.getIsAllDay())
        put("tz", e.timeZone)
        put("location", e.location)
        put("notes", e.description)
        put("repeatInterval", e.repeatInterval)
        put("repeatRule", e.repeatRule)
        put("repeatLimit", e.repeatLimit)
        put("reminders", buildJsonArray {
            listOf(e.reminder1Minutes, e.reminder2Minutes, e.reminder3Minutes).filter { it != REMINDER_OFF }.forEach { add(JsonPrimitive(it)) }
        })
    }

    fun maybeSync(context: Context, force: Boolean = false, done: ((String?) -> Unit)? = null) {
        val app = context.applicationContext
        val client = Connect.client(app)
        if (!client.isJoined || (!force && System.currentTimeMillis() - Connect.lastSync(app) < EVERY)) {
            done?.invoke(null)
            return
        }
        if (!running.compareAndSet(false, true)) {
            // one is running already: go again when it's done, so a change made now isn't left for 15 minutes
            if (force) again.set(true)
            done?.invoke(null)
            return
        }
        ensureBackgroundThread {
            val problem = try {
                if (Connect.sends(app, EVENTS)) {
                    val links = CalendarLinks.all(app).map { it.calendarId }.toSet()
                    val mirrors = HouseholdCalendars.mirrorIds(app)
                    val shared = HouseholdCalendars.shared(app)
                    val calendars = app.eventsHelper.getCalendarsSync().filter { !it.isSyncedCalendar() && it.id !in links && it.id !in mirrors }
                    val push = ConnectPush(app, client)
                    fun shareOfCalendar(id: Long?) = if (id != null && id in shared) "household:view" else "private"
                    push.push(CALENDARS, calendars.associate { c ->
                        c.id.toString() to buildJsonObject {
                            put("name", c.title)
                            put("color", String.format("#%06X", c.color and 0xFFFFFF))
                            put("kind", "own")
                        }
                    }) { local -> shareOfCalendar(local.toLongOrNull()) }
                    val ids = calendars.mapNotNull { it.id }
                    val events = if (ids.isEmpty()) emptyList() else app.eventsDB.getAllEventsWithCalendarIds(ids)
                    val calendarOf = events.associate { it.id.toString() to it.calendarId }
                    push.push(EVENTS, events.filter { it.id != null }.associate { e ->
                        e.id.toString() to eventData(e, e.calendarId.toString())
                    }) { local -> shareOfCalendar(calendarOf[local]) }
                    try {
                        HouseholdCalendars.learnAdmin(app, client.hello())
                    } catch (_: Exception) {
                    }
                    // what was changed here in Home Assistant calendars it can change, back to Home Assistant,
                    // and in the household's calendars you can change, back to the server
                    val haProblem = try {
                        HouseholdCalendars.sendHaChanges(app, client)
                        HouseholdCalendars.sendHouseChanges(app, client)
                        null
                    } catch (e: Exception) {
                        e
                    }
                    // and other people's household calendars, down to this phone
                    HouseholdCalendars.pull(app, client)
                    haProblem?.let { throw it }
                }
                Connect.setLastSync(app, System.currentTimeMillis())
                null
            } catch (e: Exception) {
                e.message ?: e.javaClass.simpleName
            } finally {
                running.set(false)
            }
            Connect.setLastProblem(app, problem)
            done?.invoke(problem)
            if (again.getAndSet(false)) maybeSync(app, force = true)
        }
    }
}
