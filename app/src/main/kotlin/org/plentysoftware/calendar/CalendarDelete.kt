package org.plentysoftware.calendar

import android.app.Activity
import android.content.Context
import com.google.gson.Gson
import org.fossify.calendar.R
import org.fossify.calendar.extensions.config
import org.fossify.calendar.extensions.eventsDB
import org.fossify.calendar.extensions.eventsHelper
import org.fossify.calendar.extensions.updateWidgets
import org.fossify.calendar.helpers.LOCAL_CALENDAR_ID
import org.fossify.calendar.models.CalendarEntity
import org.fossify.calendar.models.Event
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.bin.PlentyBin
import org.plentysoftware.connect.Connect
import org.plentysoftware.ui.PlentyDialogs

/**
 * Deleting a calendar (0.11). Your own calendars can be deleted: the calendar and every event in it go to the
 * recycle bin as one entry, so it all comes back together. On your server it goes from every phone it syncs to.
 *
 * Calendars that aren't yours to delete (other people's shared with you, the household's, accounts' like DAVx⁵,
 * Home Assistant's, and this phone's first calendar, which new events fall back to) can be hidden instead, and the
 * reason is said. A link on this phone is removed the way it always was (it can be added again any time).
 */
object CalendarDelete {
    const val KIND = "calendar"

    enum class What { DELETE, REMOVE_LINK, REMOVE_SERVER_LINK, HIDE }

    fun register() {
        PlentyBin.restorers[KIND] = { c, e -> restore(c, e) }
    }

    /** What deleting [c] does (read off the main thread: [CalendarStatus.Facts] reads settings only). */
    fun what(f: CalendarStatus.Facts, c: CalendarEntity): What {
        val id = c.id ?: return What.HIDE
        return whatOf(
            account = c.isSyncedCalendar(),
            homeAssistant = id in f.ha,
            phoneLink = id in f.links,
            fromServer = f.house[id] != null,
            first = id == LOCAL_CALENDAR_ID,
            yourServerLink = id in f.ownServerLinks,
        )
    }

    /** The rule behind [what], on its own so it can be tested. */
    fun whatOf(account: Boolean, homeAssistant: Boolean, phoneLink: Boolean, fromServer: Boolean, first: Boolean, yourServerLink: Boolean = false): What = when {
        // a calendar link on the server that you added (or the household's, for an admin): removed there, for everyone
        yourServerLink -> What.REMOVE_SERVER_LINK
        account || homeAssistant || fromServer || first -> What.HIDE
        phoneLink -> What.REMOVE_LINK
        else -> What.DELETE
    }

    /** The words for what deleting [c] does, for a button or menu row ("Delete", "Remove link", "Hide"). */
    fun label(context: Context, what: What) = context.getString(
        when (what) {
            What.DELETE -> R.string.cd_delete
            What.REMOVE_LINK, What.REMOVE_SERVER_LINK -> R.string.cl_remove
            What.HIDE -> R.string.cd_hide
        }
    )

    /** Why a calendar can only be hidden here, in a sentence. */
    fun whyHide(context: Context, f: CalendarStatus.Facts, c: CalendarEntity): String {
        val id = c.id
        return context.getString(
            when {
                c.isSyncedCalendar() -> R.string.cd_why_account
                id != null && id in f.ha -> R.string.cd_why_ha
                id != null && f.house[id]?.kind == "link" -> R.string.cd_why_server_link
                id != null && f.house[id]?.owner?.isEmpty() == true -> R.string.cd_why_other_phone
                id != null && f.house[id] != null -> R.string.cd_why_theirs
                else -> R.string.cd_why_first
            }
        )
    }

    /** Asks, then deletes (or removes the link, or hides). [done] runs on the main thread afterwards. */
    fun ask(a: Activity, c: CalendarEntity, done: () -> Unit) {
        ensureBackgroundThread {
            val f = CalendarStatus.Facts(a)
            val what = what(f, c)
            val why = if (what == What.HIDE) whyHide(a, f, c) else null
            a.runOnUiThread {
                if (a.isFinishing || a.isDestroyed) return@runOnUiThread
                val name = c.getDisplayTitle()
                when (what) {
                    What.DELETE -> PlentyDialogs.show(
                        a, a.getString(R.string.cd_delete_title, name), a.getString(R.string.cd_delete_sure, PlentyBin.DAYS),
                        a.getString(R.string.cd_delete), { delete(a, c, done) }, a.getString(org.fossify.commons.R.string.cancel),
                    )
                    What.REMOVE_SERVER_LINK -> {
                        val record = f.house[c.id]?.record
                        if (record == null) done() else PlentyDialogs.show(
                            a, a.getString(R.string.cl_remove), a.getString(R.string.cl_remove_server_confirm, name),
                            a.getString(R.string.cl_remove), { removeServerLink(a, c, record, done) }, a.getString(org.fossify.commons.R.string.cancel),
                        )
                    }
                    What.REMOVE_LINK -> {
                        val link = CalendarLinks.all(a).firstOrNull { it.calendarId == c.id }
                        val simple = a as? org.fossify.calendar.activities.SimpleActivity
                        if (link == null || simple == null) done() else PlentyDialogs.show(
                            a, a.getString(R.string.cl_remove), a.getString(R.string.cl_remove_confirm, link.name),
                            a.getString(R.string.cl_remove), { CalendarLinks.remove(simple, link) { a.runOnUiThread(done) } }, a.getString(org.fossify.commons.R.string.cancel),
                        )
                    }
                    What.HIDE -> PlentyDialogs.show(
                        a, a.getString(R.string.cd_hide_title, name), why.orEmpty(), a.getString(R.string.cd_hide), {
                            a.config.removeDisplayCalendars(hashSetOf(c.id.toString()))
                            a.updateWidgets()
                            done()
                        }, a.getString(org.fossify.commons.R.string.cancel),
                    )
                }
            }
        }
    }

    /** Removes a calendar link from the server (server 0.20.0): it goes from every phone; its calendar here goes now. */
    private fun removeServerLink(a: Activity, c: CalendarEntity, record: String, done: () -> Unit) {
        val app = a.applicationContext
        ensureBackgroundThread {
            val problem = try {
                Connect.client(app).call("DELETE", "/api/v1/links/$record")
                null
            } catch (e: Exception) {
                ServerWords.of(app, e)
            }
            if (problem == null) {
                // the server's delete comes down on the next sync too; this phone needn't wait for it
                app.eventsHelper.getCalendarsSync().firstOrNull { it.id == c.id }?.let {
                    HouseholdCalendars.forgetServerCalendar(app, record)
                    app.eventsHelper.deleteCalendars(arrayListOf(it), deleteEvents = true)
                }
                app.updateWidgets()
                CalendarSync.maybeSync(app, force = true)
            }
            a.runOnUiThread {
                if (problem != null) a.toast(problem) else done()
            }
        }
    }

    private fun delete(a: Activity, c: CalendarEntity, done: () -> Unit) {
        val id = c.id ?: return
        val app = a.applicationContext
        ensureBackgroundThread {
            // every event and task in it (tasks too, which getAllEventsWithCalendarIds leaves out)
            val events = app.eventsDB.getEventAndTasksIdsByCalendar(id).mapNotNull { e ->
                try {
                    app.eventsDB.getEventOrTaskWithId(e)
                } catch (_: Exception) {
                    null
                }
            }
            keep(app, c, events)
            // the events first, while the calendar is still here, so the next sync tells the server they're gone
            // (a calendar that's simply missing is never taken as "delete everything in it")
            app.eventsHelper.deleteEventsAndTasksWithCalendarId(id)
            val finish = {
                app.eventsHelper.deleteCalendars(arrayListOf(c), true)
                HouseholdCalendars.forgetCalendar(app, id)
                app.updateWidgets()
                a.runOnUiThread {
                    PlentyBin.tellIfPending(a)
                    done()
                }
                // and the calendar itself goes from the server
                CalendarSync.maybeSync(app, force = true)
            }
            if (Connect.client(app).isJoined && id !in HouseholdCalendars.localOnly(app)) {
                CalendarSync.maybeSync(app, force = true) { finish() }
            } else {
                finish()
            }
        }
    }

    /**
     * Deletes a calendar without asking, the same way as [ask]'s Delete (the calendar and its events to the recycle bin
     * as one entry): another of your phones deleted it. From a background thread.
     */
    fun deleteHere(context: Context, c: CalendarEntity) {
        val id = c.id ?: return
        val events = context.eventsDB.getEventAndTasksIdsByCalendar(id).mapNotNull { e ->
            try {
                context.eventsDB.getEventOrTaskWithId(e)
            } catch (_: Exception) {
                null
            }
        }
        keep(context, c, events)
        context.eventsHelper.deleteEventsAndTasksWithCalendarId(id)
        context.eventsHelper.deleteCalendars(arrayListOf(c), true)
        HouseholdCalendars.forgetCalendar(context, id)
        context.updateWidgets()
    }

    /** The calendar and its events as one recycle bin entry. */
    private fun keep(context: Context, c: CalendarEntity, events: List<Event>) {
        val data = Gson().toJson(Kept(c.title, c.color, events))
        PlentyBin.put(
            context, KIND, c.title,
            context.resources.getQuantityString(R.plurals.co_bin_events, events.size, events.size), data,
        )
    }

    private class Kept(val title: String, val color: Int, val events: List<Event>)

    /** Brings a deleted calendar back as a new calendar with its events (named "… (restored)" if the name's taken). */
    fun restore(context: Context, e: PlentyBin.Entry): Boolean {
        val kept = try {
            Gson().fromJson(e.data, Kept::class.java)
        } catch (_: Exception) {
            null
        } ?: return false
        var title = kept.title
        if (context.eventsHelper.getCalendarIdWithTitle(title) != -1L) title = context.getString(R.string.cd_restored_name, kept.title)
        val newId = context.eventsHelper.insertOrUpdateCalendarSync(CalendarEntity(null, title, kept.color))
        if (newId <= 0) return false
        context.config.addDisplayCalendar(newId.toString())
        var ok = true
        kept.events.forEach { ev ->
            val copy = ev.copy()
            copy.id = null
            copy.calendarId = newId
            // a fresh copy for the server: it gets new ids when it's sent
            if (copy.importId.startsWith(HouseholdCalendars.IMPORT_PREFIX)) copy.importId = ""
            val latch = java.util.concurrent.CountDownLatch(1)
            context.eventsHelper.insertEvent(copy, addToCalDAV = false, showToasts = false) { newEvent -> if (newEvent <= 0) ok = false; latch.countDown() }
            latch.await(10, java.util.concurrent.TimeUnit.SECONDS)
        }
        CalendarSync.maybeSync(context, force = true)
        return ok
    }
}
