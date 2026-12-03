package org.plentysoftware.calendar

import android.app.Activity
import android.app.Dialog
import android.content.Intent
import android.graphics.Color
import android.graphics.drawable.ColorDrawable
import android.view.Gravity
import android.view.ViewGroup
import android.view.WindowManager
import android.widget.LinearLayout
import android.widget.ScrollView
import org.plentysoftware.ui.PlentyUi
import org.fossify.calendar.R
import org.fossify.calendar.dialogs.EditCalendarDialog
import org.fossify.calendar.extensions.config
import org.fossify.calendar.extensions.eventsHelper
import org.fossify.calendar.models.CalendarEntity
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.helpers.ensureBackgroundThread

/**
 * The Calendars panel (like Google Calendar's side menu): every calendar with a tick box to show or hide it,
 * grouped (yours, shared with you, Home Assistant, calendar links, phone accounts), each saying what it is.
 * Show all, Hide all, New calendar, and Sharing calendars. Replaces the strip of calendar names along the bottom.
 */
object CalendarsPanel {
    fun show(a: Activity, changed: () -> Unit) {
        a.eventsHelper.getCalendars(a, false) { calendars ->
            ensureBackgroundThread {
                val facts = CalendarStatus.Facts(a)
                val list = CalendarStatus.sorted(facts, calendars)
                val statuses = list.associate { it.id to CalendarStatus.of(a, facts, it) }
                a.runOnUiThread { if (!a.isFinishing && !a.isDestroyed) open(a, facts, list, statuses, changed) }
            }
        }
    }

    private fun open(a: Activity, facts: CalendarStatus.Facts, list: List<CalendarEntity>, statuses: Map<Long?, String>, changed: () -> Unit) {
        val config = a.config
        val shown = HashSet(config.displayCalendars)
        var dirty = false
        val dialog = Dialog(a)
        val rows = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL }
        fun save() {
            dirty = true
            config.displayCalendars = HashSet(shown)
        }
        fun draw() {
            rows.removeAllViews()
            var group: CalendarStatus.Group? = null
            for (c in list) {
                val g = CalendarStatus.group(facts, c)
                if (g != group) {
                    rows.addView(CalendarRows.heading(a, CalendarStatus.groupTitle(a, g)))
                    group = g
                }
                val id = c.id?.toString() ?: continue
                rows.addView(CalendarRows.showRow(a, c.getDisplayTitle(), c.color, statuses[c.id], id in shown) { on ->
                    if (on) shown.add(id) else shown.remove(id)
                    save()
                })
            }
        }
        draw()
        val all = LinearLayout(a).apply {
            orientation = LinearLayout.HORIZONTAL
            addView(CalendarRows.button(a, a.getString(R.string.cs_show_all), filled = false) {
                shown.addAll(list.mapNotNull { it.id?.toString() })
                save()
                draw()
            }.apply { layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { setMargins(PlentyUi.dp(a, 16), 0, PlentyUi.dp(a, 6), 0) } })
            addView(CalendarRows.button(a, a.getString(R.string.cs_hide_all), filled = false) {
                shown.clear()
                save()
                draw()
            }.apply { layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { setMargins(PlentyUi.dp(a, 6), 0, PlentyUi.dp(a, 16), 0) } })
        }
        val body = LinearLayout(a).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(0, PlentyUi.dp(a, 24), 0, PlentyUi.dp(a, 24))
            addView(PlentyUi.text(a, a.getString(R.string.cs_calendars), 1.5f, bold = true).apply {
                setPadding(PlentyUi.dp(a, 16), 0, PlentyUi.dp(a, 16), PlentyUi.dp(a, 4))
                androidx.core.view.ViewCompat.setAccessibilityHeading(this, true)
            })
            addView(PlentyUi.text(a, a.getString(R.string.cs_calendars_desc), 0.85f).apply {
                alpha = 0.75f
                setPadding(PlentyUi.dp(a, 16), 0, PlentyUi.dp(a, 16), PlentyUi.dp(a, 8))
            })
            addView(all)
            addView(rows)
            addView(CalendarRows.button(a, a.getString(R.string.cs_new_calendar)) {
                dialog.dismiss()
                EditCalendarDialog(a) { changed() }
            }.apply { (layoutParams as LinearLayout.LayoutParams).topMargin = PlentyUi.dp(a, 20) })
            addView(CalendarRows.button(a, a.getString(R.string.ch_household), filled = false) {
                dialog.dismiss()
                a.startActivity(Intent(a, CalendarSettingsActivity::class.java).putExtra(org.plentysoftware.settings.PlentySettingsScreen.EXTRA_PAGE, CalendarSettingsActivity.HOUSEHOLD))
            })
        }
        dialog.setContentView(ScrollView(a).apply {
            addView(body)
            setBackgroundColor(a.getProperBackgroundColor())
        })
        dialog.setOnDismissListener { if (dirty) changed() }
        dialog.window?.apply {
            setBackgroundDrawable(ColorDrawable(Color.TRANSPARENT))
            setGravity(Gravity.START)
            setLayout((a.resources.displayMetrics.widthPixels * 0.86f).toInt(), WindowManager.LayoutParams.MATCH_PARENT)
            setWindowAnimations(R.style.PlentySidePanel)
        }
        dialog.show()
    }
}
