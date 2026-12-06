package org.plentysoftware.calendar

import android.content.Context
import org.plentysoftware.connect.Connect
import org.plentysoftware.connect.ConnectPush
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.fossify.calendar.extensions.eventsDB
import org.fossify.calendar.extensions.eventsHelper
import org.fossify.calendar.helpers.REMINDER_OFF
import org.fossify.calendar.R
import org.fossify.commons.helpers.ensureBackgroundThread
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Your calendars and their events on Plenty Connect (0.7: both ways, see [HouseholdCalendars]). Calendars from
 * accounts (DAVx⁵, Google) sync through their own apps, calendar links are fetched by each phone, and calendars
 * kept on this phone only stay here, so none of those are sent.
 */
object CalendarSync {
    const val CALENDARS = "calendars"
    const val EVENTS = "events"
    private const val EVERY = 60 * 1000L
    private val running = AtomicBoolean(false)
    private val again = AtomicBoolean(false)

    /** An event as the server keeps it ([calendar]: its calendar's record id, or this phone's own calendar id). */
    fun eventData(e: org.fossify.calendar.models.Event, calendar: String) = buildJsonObject {
        put("calendar", calendar)
        put("title", e.title)
        // an all-day event's days as midnight UTC, as the server keeps them (see HouseholdCalendars.allDayToWire)
        val allDay = e.getIsAllDay()
        put("start", if (allDay) HouseholdCalendars.allDayToWire(e.startTS) else e.startTS * 1000)
        put("end", if (allDay) maxOf(HouseholdCalendars.allDayToWire(e.endTS), HouseholdCalendars.allDayToWire(e.startTS)) else e.endTS * 1000)
        put("allDay", allDay)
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

    /** The first calendar or event the server didn't keep, by name with why, and how many more (null: none). */
    internal fun summary(context: Context, refused: List<Pair<String, String>>): String? {
        val (name, why) = refused.firstOrNull() ?: return null
        val first = if (name.isBlank()) why else context.getString(R.string.cs_sync_named, name, why)
        val more = refused.size - 1
        return if (more == 0) first else first + " " + context.resources.getQuantityString(R.plurals.cs_sync_more, more, more)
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
                    // first, your own calendars and events from an old install or an old phone come back (once each)
                    HouseholdCalendars.restore(app, client)
                    // your calendars (names, colours, who they're shared with); their events go both ways below
                    val calendars = HouseholdCalendars.ownCalendars(app)
                    val pushed = ConnectPush(app, client).push(CALENDARS, calendars.associate { c ->
                        c.id.toString() to buildJsonObject {
                            put("name", c.title)
                            put("color", String.format("#%06X", c.color and 0xFFFFFF))
                            put("kind", "own")
                        }
                    }) { local -> local.toLongOrNull()?.let { HouseholdCalendars.shareOf(app, it) } ?: "private" }
                    try {
                        HouseholdCalendars.learnHello(app, client.hello())
                    } catch (_: Exception) {
                    }
                    // what was changed here in Home Assistant calendars it can change, back to Home Assistant,
                    // and in every calendar you can edit, to the server
                    val problem = try {
                        HouseholdCalendars.sendHaChanges(app, client)
                        null
                    } catch (e: Exception) {
                        e
                    }
                    // what the server didn't keep: each calendar or event by name, with why
                    val refused = pushed.problems.map { p -> (calendars.firstOrNull { it.id.toString() == p.localId }?.title ?: "") to p.words } +
                        HouseholdCalendars.sendEvents(app, client)
                    // and everything from the server: shared with you, the household's, yours from your other phones
                    HouseholdCalendars.pull(app, client)
                    // synced: what's on the server is here now, even if Home Assistant turned a change down
                    Connect.setLastSync(app, System.currentTimeMillis())
                    problem?.let { throw it }
                    summary(app, refused)?.let { throw IllegalStateException(it) }
                } else {
                    Connect.setLastSync(app, System.currentTimeMillis())
                }
                null
            } catch (e: Exception) {
                e.message ?: e.javaClass.simpleName
            } finally {
                running.set(false)
            }
            Connect.setLastProblem(app, problem)
            // what came from the server, in Android's store for other apps too (when that's on)
            AndroidCalendars.soon(app)
            done?.invoke(problem)
            if (again.getAndSet(false)) maybeSync(app, force = true)
        }
    }
}
