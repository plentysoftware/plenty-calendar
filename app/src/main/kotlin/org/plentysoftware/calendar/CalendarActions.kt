package org.plentysoftware.calendar

import android.app.Activity
import org.fossify.calendar.R
import org.fossify.calendar.dialogs.EditCalendarDialog
import org.fossify.calendar.extensions.shareCalendar
import org.fossify.calendar.models.CalendarEntity
import org.plentysoftware.settings.PlentySettingsScreen
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyListItem
import org.plentysoftware.ui.list

/**
 * What you can do with one calendar, the same wherever it's listed (the Calendars panel's ⋮, a tap on the Calendars
 * settings page): edit it (name, colour, where it's kept, sharing), open its link's page, and delete it (or remove its
 * link, or hide it, when it isn't yours to delete), in red at the bottom so it's easy to find.
 */
object CalendarActions {
    fun menu(a: Activity, c: CalendarEntity, f: CalendarStatus.Facts, changed: () -> Unit) {
        if (a.isFinishing || a.isDestroyed) return
        val id = c.id ?: return
        val what = CalendarDelete.what(f, c)
        val phoneLink = CalendarLinks.all(a).firstOrNull { it.calendarId == id }
        val items = listOfNotNull(
            PlentyListItem(a.getString(R.string.cp_edit), a.getString(R.string.cp_edit_info), R.drawable.cal_ic_edit) {
                EditCalendarDialog(a, c.copy()) { changed() }
            },
            // a link's own page: when it was fetched, how often, refresh now, share with family
            phoneLink?.let {
                PlentyListItem(a.getString(R.string.ca_link_page), a.getString(R.string.ca_link_page_info), R.drawable.cal_ic_link) {
                    PlentySettingsScreen.open(a, CalendarSettingsActivity::class.java, CalendarSettingsActivity.LINK + it.id)
                }
            },
            // a copy for someone else, once (a QR code, Wi-Fi, Bluetooth or another app): not kept in step
            (a as? org.fossify.commons.activities.BaseSimpleActivity)?.let { simple ->
                PlentyListItem(a.getString(R.string.ca_send_copy), a.getString(R.string.ca_send_copy_info), R.drawable.cal_ic_share) {
                    simple.shareCalendar(id, c.getDisplayTitle())
                }
            },
            if (what == CalendarDelete.What.REMOVE_SERVER_LINK) {
                PlentyListItem(a.getString(R.string.ca_link_page), a.getString(R.string.ca_server_link_page_info), R.drawable.cal_ic_link) {
                    PlentySettingsScreen.open(a, CalendarSettingsActivity::class.java, CalendarSettingsActivity.SERVER_LINK + id)
                }
            } else null,
            PlentyListItem(
                CalendarDelete.label(a, what),
                if (what == CalendarDelete.What.HIDE) a.getString(R.string.ca_hide_info) else null,
                if (what == CalendarDelete.What.HIDE) R.drawable.cal_ic_hide else R.drawable.cal_ic_delete,
                danger = what != CalendarDelete.What.HIDE,
            ) {
                CalendarDelete.ask(a, c) { changed() }
            },
        )
        PlentyDialogs.list(a, c.getDisplayTitle(), CalendarStatus.of(a, f, c), items)
    }

    /** "Delete a calendar": pick which (each with what deleting it does), then the usual question. */
    fun pickToDelete(a: Activity, calendars: List<CalendarEntity>, f: CalendarStatus.Facts, changed: () -> Unit) {
        if (a.isFinishing || a.isDestroyed) return
        val items = CalendarStatus.sorted(f, calendars).filter { it.id != null }.map { c ->
            val what = CalendarDelete.what(f, c)
            PlentyListItem(c.getDisplayTitle(), CalendarDelete.label(a, what) + " · " + CalendarStatus.of(a, f, c)) {
                CalendarDelete.ask(a, c) { changed() }
            }
        }
        PlentyDialogs.list(a, a.getString(R.string.ca_delete_title), a.getString(R.string.ca_delete_intro), items)
    }
}
