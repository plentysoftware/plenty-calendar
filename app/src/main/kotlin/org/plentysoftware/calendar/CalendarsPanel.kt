package org.plentysoftware.calendar

import android.app.Activity
import android.app.Dialog
import android.graphics.Color
import android.graphics.drawable.ColorDrawable
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.widget.LinearLayout
import android.widget.ScrollView
import androidx.core.view.ViewCompat
import org.fossify.calendar.R
import org.fossify.calendar.dialogs.EditCalendarDialog
import org.fossify.calendar.extensions.config
import org.fossify.calendar.extensions.eventsHelper
import org.fossify.calendar.models.CalendarEntity
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyUi

/**
 * The Calendars panel, opened from the Calendars button on the bottom bar (0.11: a panel that slides up from the
 * bottom, in place of the side menu). Every calendar with a tick box to show or hide it, in the agreed groups:
 * account, shared, linked (read only), Home Assistant and local (this phone only), each saying what it is. Hold a
 * calendar to edit, share or delete it. Show all, Hide all, New calendar and Manage (Settings, Calendars).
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
        val dp = { v: Int -> PlentyUi.dp(a, v) }
        val rows = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL }
        fun save() {
            dirty = true
            config.displayCalendars = HashSet(shown)
        }
        fun draw() {
            rows.removeAllViews()
            var group: CalendarStatus.Group? = null
            var card: LinearLayout? = null
            for (c in list) {
                val g = CalendarStatus.group(facts, c)
                if (g != group || card == null) {
                    rows.addView(CalendarRows.heading(a, CalendarStatus.groupTitle(a, g), CalendarStatus.groupNote(a, g), inset = 22))
                    card = CalendarRows.card(a)
                    rows.addView(card)
                    group = g
                }
                val id = c.id?.toString() ?: continue
                card.addView(CalendarRows.showRow(a, c.getDisplayTitle(), c.color, statuses[c.id], id in shown) { on ->
                    if (on) shown.add(id) else shown.remove(id)
                    save()
                }.apply {
                    // hold: edit (name, colour, where it's kept, sharing) or delete
                    setOnLongClickListener {
                        CalendarMenu.show(a, c.getDisplayTitle(), listOf(
                            CalendarMenu.Row(R.drawable.cal_ic_edit, a.getString(R.string.cp_edit), a.getString(R.string.cp_edit_info)) {
                                dialog.dismiss()
                                EditCalendarDialog(a, c.copy()) { changed() }
                            },
                            CalendarMenu.Row(
                                if (CalendarDelete.what(facts, c) == CalendarDelete.What.HIDE) R.drawable.cal_ic_hide else R.drawable.cal_ic_delete,
                                a.getString(
                                    when (CalendarDelete.what(facts, c)) {
                                        CalendarDelete.What.DELETE -> R.string.cd_delete
                                        CalendarDelete.What.REMOVE_LINK -> R.string.cl_remove
                                        CalendarDelete.What.HIDE -> R.string.cd_hide
                                    }
                                ),
                            ) {
                                dialog.dismiss()
                                CalendarDelete.ask(a, c) { changed() }
                            },
                        ), null)
                        true
                    }
                })
            }
            if (list.isEmpty()) rows.addView(PlentyUi.text(a, a.getString(R.string.cp_none), 0.95f).apply { setPadding(dp(20), dp(12), dp(20), dp(12)) })
        }
        draw()
        val all = LinearLayout(a).apply {
            orientation = LinearLayout.HORIZONTAL
            addView(CalendarRows.button(a, a.getString(R.string.cs_show_all), filled = false) {
                shown.addAll(list.mapNotNull { it.id?.toString() })
                save()
                draw()
            }.apply { layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { setMargins(dp(16), 0, dp(6), 0) } })
            addView(CalendarRows.button(a, a.getString(R.string.cs_hide_all), filled = false) {
                shown.clear()
                save()
                draw()
            }.apply { layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { setMargins(dp(6), 0, dp(16), 0) } })
        }
        val bottom = LinearLayout(a).apply {
            orientation = LinearLayout.HORIZONTAL
            setPadding(0, dp(16), 0, 0)
            addView(CalendarRows.button(a, a.getString(R.string.cs_new_calendar)) {
                dialog.dismiss()
                EditCalendarDialog(a) { changed() }
            }.apply { layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { setMargins(dp(16), 0, dp(6), 0) } })
            addView(CalendarRows.button(a, a.getString(R.string.cp_manage), filled = false) {
                dialog.dismiss()
                org.plentysoftware.settings.PlentySettingsScreen.open(a, CalendarSettingsActivity::class.java, CalendarSettingsActivity.CALENDARS)
            }.apply { layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { setMargins(dp(6), 0, dp(16), 0) } })
        }
        val handle = View(a).apply {
            background = PlentyUi.rounded(a, PlentyTheme.mix(a.getColor(android.R.color.darker_gray), PlentyUi.cardColor(a), 0.4f), 3)
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }
        val body = LinearLayout(a).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(0, dp(10), 0, dp(20))
            addView(handle, LinearLayout.LayoutParams(dp(40), dp(5)).apply { gravity = Gravity.CENTER_HORIZONTAL; bottomMargin = dp(12) })
            addView(PlentyUi.text(a, a.getString(R.string.cs_calendars), 1.5f, bold = true).apply {
                setPadding(dp(20), 0, dp(20), dp(4))
                ViewCompat.setAccessibilityHeading(this, true)
            })
            addView(PlentyUi.text(a, a.getString(R.string.cs_calendars_desc), 0.85f).apply {
                alpha = 0.75f
                setPadding(dp(20), 0, dp(20), dp(10))
            })
            addView(all)
            addView(rows)
            addView(bottom)
        }
        val scroll = ScrollView(a).apply {
            addView(body)
            background = PlentyUi.rounded(a, a.getProperBackgroundColor(), 28, bottom = false)
        }
        dialog.setContentView(scroll)
        dialog.setOnDismissListener { if (dirty) changed() }
        dialog.setCanceledOnTouchOutside(true)
        dialog.window?.apply {
            setBackgroundDrawable(ColorDrawable(Color.TRANSPARENT))
            setGravity(Gravity.BOTTOM)
            setLayout(WindowManager.LayoutParams.MATCH_PARENT, WindowManager.LayoutParams.WRAP_CONTENT)
            setWindowAnimations(R.style.PlentyBottomPanel)
            setDimAmount(0.45f)
            addFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND)
            // the panel's own navigation-bar room
            androidx.core.view.WindowCompat.setDecorFitsSystemWindows(this, true)
        }
        // never taller than 90% of the screen: the top of the page shows above it, so it reads as a panel
        scroll.post {
            val max = (a.resources.displayMetrics.heightPixels * 0.9f).toInt()
            if (scroll.height > max) dialog.window?.setLayout(WindowManager.LayoutParams.MATCH_PARENT, max)
        }
        dialog.show()
    }
}
