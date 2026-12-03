package org.fossify.calendar.dialogs

import android.app.Activity
import android.widget.LinearLayout
import android.widget.ScrollView
import androidx.appcompat.app.AlertDialog
import org.plentysoftware.calendar.CalendarRows
import org.plentysoftware.calendar.CalendarStatus
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.showPlenty
import org.fossify.calendar.R
import org.fossify.calendar.extensions.eventsHelper
import org.fossify.calendar.models.CalendarEntity
import org.fossify.commons.extensions.hideKeyboard
import org.fossify.commons.helpers.ensureBackgroundThread

/**
 * Picking a calendar (for an event, a task, or what an import goes into). Plenty: each calendar with its colour and
 * what it is underneath ("Synced", "Synced · shared with Emily", "On this phone only", "Emily's · view only"…), grouped
 * (yours, shared with you, Home Assistant, links, phone accounts), the picked one ticked, and New calendar as a
 * button at the bottom. Calendars you can't add to (view only) are greyed out when [showOnlyWritable].
 */
class SelectCalendarDialog(
    val activity: Activity,
    val currCalendar: Long,
    val showCalDAVCalendars: Boolean,
    val showNewCalendarOption: Boolean,
    val addLastUsedOneAsFirstOption: Boolean,
    val showOnlyWritable: Boolean,
    var showManageCalendars: Boolean,
    val callback: (calendar: CalendarEntity) -> Unit
) {
    companion object {
        private const val LAST_USED_CALENDAR_ID = -1L
    }

    private var dialog: AlertDialog? = null

    init {
        activity.eventsHelper.getCalendars(activity, showOnlyWritable) { calendars ->
            ensureBackgroundThread {
                val facts = CalendarStatus.Facts(activity)
                val list = CalendarStatus.sorted(facts, calendars.filter { showCalDAVCalendars || it.caldavCalendarId == 0 })
                val statuses = list.associate { it.id to CalendarStatus.of(activity, facts, it) }
                activity.runOnUiThread { if (!activity.isFinishing && !activity.isDestroyed) show(facts, list, statuses) }
            }
        }
    }

    private fun show(facts: CalendarStatus.Facts, list: List<CalendarEntity>, statuses: Map<Long?, String>) {
        val a = activity
        val body = LinearLayout(a).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(0, PlentyUi.dp(a, 4), 0, PlentyUi.dp(a, 12))
        }
        if (addLastUsedOneAsFirstOption) {
            body.addView(CalendarRows.pickRow(a, a.getString(R.string.last_used_one), android.graphics.Color.TRANSPARENT, null, currCalendar == LAST_USED_CALENDAR_ID) {
                pick(CalendarEntity(LAST_USED_CALENDAR_ID, a.getString(R.string.last_used_one), android.graphics.Color.TRANSPARENT, 0))
            })
        }
        var group: CalendarStatus.Group? = null
        for (c in list) {
            val g = CalendarStatus.group(facts, c)
            if (g != group) {
                body.addView(CalendarRows.heading(a, CalendarStatus.groupTitle(a, g)))
                group = g
            }
            // where events go: not into ones you can only view
            val canAdd = !showOnlyWritable || CalendarStatus.canAdd(facts, c)
            body.addView(CalendarRows.pickRow(a, c.getDisplayTitle(), c.color, statuses[c.id], c.id == currCalendar, canAdd) { pick(c) })
        }
        if (showNewCalendarOption) {
            body.addView(CalendarRows.button(a, a.getString(R.string.cs_new_calendar)) {
                EditCalendarDialog(a) {
                    callback(it)
                    a.hideKeyboard()
                    dialog?.dismiss()
                }
            })
        }
        if (showManageCalendars) {
            body.addView(CalendarRows.button(a, a.getString(R.string.cs_your_calendars), filled = false) {
                // Plenty's page for your calendars (each one's sharing, New calendar), in the Plenty look
                org.plentysoftware.settings.PlentySettingsScreen.open(a, org.plentysoftware.calendar.CalendarSettingsActivity::class.java, org.plentysoftware.calendar.CalendarSettingsActivity.HOUSEHOLD)
                dialog?.dismiss()
            })
        }
        dialog = AlertDialog.Builder(a)
            .setTitle(R.string.cs_pick_calendar)
            .setView(ScrollView(a).apply { addView(body) })
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .showPlenty(a)
    }

    private fun pick(calendar: CalendarEntity) {
        callback(calendar)
        dialog?.dismiss()
    }
}
