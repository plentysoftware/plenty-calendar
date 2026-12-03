package org.plentysoftware.calendar

import android.content.Context
import com.google.gson.Gson
import org.plentysoftware.bin.PlentyBin
import org.fossify.calendar.extensions.eventsDB
import org.fossify.calendar.extensions.eventsHelper
import org.fossify.calendar.models.Event
import java.text.DateFormat
import java.util.Date

/**
 * Deleted events and tasks go to the recycle bin (with every repeat) and come back into the same calendar.
 * Only what you delete yourself: syncing, removing a calendar link or a household calendar don't fill the bin.
 */
object CalendarBin {
    const val KIND = "event"

    fun register() {
        PlentyBin.restorers[KIND] = { c, e -> restore(c, e) }
        PlentyBin.restorers[KIND_ALL] = { c, e -> restoreAll(c, e) }
    }

    /** Call on a background thread, just before deleting [ids]. */
    fun keep(context: Context, ids: List<Long>) {
        ids.forEach { id ->
            try {
                val event = context.eventsDB.getEventOrTaskWithId(id) ?: return@forEach
                val when_ = DateFormat.getDateTimeInstance(DateFormat.MEDIUM, DateFormat.SHORT).format(Date(event.startTS * 1000))
                PlentyBin.put(context, KIND, event.title, when_, Gson().toJson(event))
            } catch (_: Exception) {
            }
        }
    }

    /** Every event at once ("Delete every event"): one entry in the bin that brings them all back. */
    fun keepAll(context: Context, ids: List<Long>) {
        val events = ids.mapNotNull { id -> try { context.eventsDB.getEventOrTaskWithId(id) } catch (_: Exception) { null } }
        if (events.isEmpty()) return
        PlentyBin.put(context, KIND_ALL, context.getString(org.fossify.calendar.R.string.co_bin_all), context.resources.getQuantityString(org.fossify.calendar.R.plurals.co_bin_events, events.size, events.size), Gson().toJson(events))
    }

    const val KIND_ALL = "events"

    fun restoreAll(context: Context, e: PlentyBin.Entry): Boolean {
        val events = Gson().fromJson(e.data, Array<Event>::class.java) ?: return false
        return events.map { restoreOne(context, it.copy()) }.all { it }
    }

    fun restore(context: Context, e: PlentyBin.Entry): Boolean {
        val event = Gson().fromJson(e.data, Event::class.java)?.copy() ?: return false
        return restoreOne(context, event)
    }

    private fun restoreOne(context: Context, event: Event): Boolean {
        event.id = null
        // a new copy in the calendar account, not a pointer to the deleted one
        if (event.source.startsWith("Caldav")) event.importId = ""
        var ok = false
        val done = java.util.concurrent.CountDownLatch(1)
        context.eventsHelper.insertEvent(event, addToCalDAV = true, showToasts = false) { id -> ok = id > 0; done.countDown() }
        done.await(10, java.util.concurrent.TimeUnit.SECONDS)
        return ok
    }
}
