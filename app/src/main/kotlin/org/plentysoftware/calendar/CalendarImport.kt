package org.plentysoftware.calendar

import android.net.Uri
import android.provider.OpenableColumns
import android.widget.LinearLayout
import android.widget.ScrollView
import androidx.appcompat.app.AlertDialog
import org.plentysoftware.share.PlentyProtect
import org.plentysoftware.share.ShareSheet
import org.plentysoftware.share.Sharing
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.ask
import org.plentysoftware.ui.choose
import org.plentysoftware.ui.showPlenty
import org.fossify.calendar.R
import org.fossify.calendar.activities.SimpleActivity
import org.fossify.calendar.extensions.config
import org.fossify.calendar.extensions.eventsHelper
import org.fossify.calendar.helpers.IcsImporter
import org.fossify.calendar.models.CalendarEntity
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import java.io.File

/**
 * Bringing in calendar files (.ics), one or many at once. Each file becomes its own calendar, named after the file
 * (Work.ics → "Work"), or goes into one you already have (a calendar with the same name is picked for you, so
 * bringing the same file in again doesn't make a second calendar). First a screen shows every file, how many events
 * it has and where they'll go, so each can be renamed, sent to another calendar, or left out; and where the new
 * calendars are kept (on your account by default).
 */
class CalendarImport(private val activity: SimpleActivity, private val done: () -> Unit) {
    private class Item(val path: String, val file: String, var name: String, val events: Int, var into: CalendarEntity?, var skip: Boolean = false)

    private val items = ArrayList<Item>()
    private var share = Sharing.PRIVATE
    private var place = ShareSheet.Place.ACCOUNT

    /** Reads each file (asking for a password first for one that has one), then shows what will come in. */
    fun start(uris: List<Uri>) {
        if (uris.isEmpty()) return
        fun next(i: Int) {
            if (i >= uris.size) return ensureBackgroundThread { matchExisting() }
            val uri = uris[i]
            PlentyProtect.prepareImport(activity, uri) {
                ensureBackgroundThread {
                    read(uri)
                    activity.runOnUiThread { next(i + 1) }
                }
            }
        }
        next(0)
    }

    private fun read(uri: Uri) {
        val out = File(activity.cacheDir, "import_${System.nanoTime()}.ics")
        try {
            val name = fileName(uri)
            // a calendar file bigger than this isn't one (and would run the phone out of memory or storage)
            PlentyProtect.openInput(activity, uri).use { input ->
                out.outputStream().use { o ->
                    val buf = ByteArray(64 * 1024)
                    var total = 0L
                    while (true) {
                        val n = input.read(buf)
                        if (n < 0) break
                        total += n
                        if (total > MAX_BYTES) throw IllegalStateException("too big")
                        o.write(buf, 0, n)
                    }
                }
            }
            val text = out.readText()
            val events = Regex("BEGIN:VEVENT").findAll(text).count() + Regex("BEGIN:VTODO").findAll(text).count()
            // the calendar's own name inside the file, if it has one; else the file's name
            val inside = Regex("(?m)^X-WR-CALNAME:(.+)$").find(text)?.groupValues?.get(1)?.trim()?.takeIf { it.isNotEmpty() }
            val calendar = (inside ?: name.substringBeforeLast('.')).trim().take(60).ifEmpty { activity.getString(R.string.ci_imported) }
            items.add(Item(out.absolutePath, name, calendar, events, null))
        } catch (_: Throwable) {
            out.delete()
            items.add(Item("", fileName(uri), "", 0, null, skip = true))
        }
    }

    private fun fileName(uri: Uri): String = try {
        activity.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c ->
            if (c.moveToFirst()) c.getString(0) else null
        } ?: uri.lastPathSegment ?: "calendar.ics"
    } catch (_: Exception) {
        uri.lastPathSegment ?: "calendar.ics"
    }

    /** A calendar you already have with the same name is where that file goes (so nothing is doubled up). */
    private fun matchExisting() {
        val have = activity.eventsHelper.getCalendarsSync()
        val facts = CalendarStatus.Facts(activity)
        for (it in items) {
            it.into = have.firstOrNull { c -> c.title.equals(it.name, true) && CalendarStatus.canAdd(facts, c) && !c.isSyncedCalendar() }
        }
        activity.runOnUiThread { if (!activity.isDestroyed) preview() }
    }

    private var dialog: AlertDialog? = null

    private fun preview() {
        val a = activity
        val body = LinearLayout(a).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(PlentyUi.dp(a, 8), 0, PlentyUi.dp(a, 8), PlentyUi.dp(a, 8))
        }
        fun draw() {
            body.removeAllViews()
            body.addView(PlentyUi.text(a, a.getString(R.string.ci_intro), 0.9f).apply {
                alpha = 0.8f
                setPadding(PlentyUi.dp(a, 16), 0, PlentyUi.dp(a, 16), PlentyUi.dp(a, 8))
            })
            for (it in items) {
                val where = when {
                    it.skip && it.path.isEmpty() -> a.getString(R.string.ci_unreadable)
                    it.skip -> a.getString(R.string.ci_skipped)
                    it.into != null -> a.getString(R.string.ci_into_existing, it.into!!.title)
                    else -> a.getString(R.string.ci_into_new, it.name)
                }
                val status = a.resources.getQuantityString(R.plurals.ci_events, it.events, it.events) + " · " + where
                body.addView(CalendarRows.pickRow(a, it.file, it.into?.color ?: CalendarRows.accent(a), status, false, enabled = it.path.isNotEmpty()) {
                    if (it.path.isNotEmpty()) change(it) { draw() }
                }.apply { alpha = if (it.skip) 0.5f else 1f })
            }
            if (items.any { !it.skip && it.into == null }) {
                val label = when (place) {
                    ShareSheet.Place.DEVICE -> a.getString(org.fossify.commons.R.string.plenty_place_device)
                    ShareSheet.Place.FAMILY -> Sharing.label(a, share)
                    else -> a.getString(org.fossify.commons.R.string.plenty_place_account)
                }
                body.addView(CalendarRows.heading(a, a.getString(R.string.ci_new_kept)))
                body.addView(CalendarRows.pickRow(a, label, CalendarRows.accent(a), a.getString(R.string.cs_tap_to_change), false) {
                    ShareSheet.show(a, a.getString(R.string.ci_new_kept), share, place) { s, p ->
                        share = s
                        place = p
                        draw()
                    }
                })
            }
        }
        draw()
        dialog = AlertDialog.Builder(a)
            .setTitle(a.resources.getQuantityString(R.plurals.ci_title, items.size, items.size))
            .setView(ScrollView(a).apply { addView(body) })
            .setPositiveButton(R.string.ci_bring_in) { _, _ -> go() }
            .setNegativeButton(org.fossify.commons.R.string.cancel) { _, _ -> clean() }
            .showPlenty(a)
    }

    /** One file: rename the new calendar, put it into another calendar, or leave it out. */
    private fun change(it: Item, redraw: () -> Unit) {
        val a = activity
        PlentyDialogs.choose(a, it.file, null, listOfNotNull(
            PlentyChoice(a.getString(R.string.ci_rename), a.getString(R.string.ci_rename_info)) {
                PlentyDialogs.ask(a, a.getString(R.string.ci_rename), a.getString(R.string.ci_name_hint), initial = it.name) { n ->
                    it.name = n
                    it.into = null
                    it.skip = false
                    redraw()
                }
            },
            PlentyChoice(a.getString(R.string.ci_existing), a.getString(R.string.ci_existing_info)) {
                org.fossify.calendar.dialogs.SelectCalendarDialog(a, it.into?.id ?: -3L, showCalDAVCalendars = true, showNewCalendarOption = false,
                    addLastUsedOneAsFirstOption = false, showOnlyWritable = true, showManageCalendars = false) { c ->
                    it.into = c
                    it.skip = false
                    redraw()
                }
            },
            if (it.skip) PlentyChoice(a.getString(R.string.ci_include)) { it.skip = false; redraw() }
            else PlentyChoice(a.getString(R.string.ci_skip)) { it.skip = true; redraw() },
        ))
    }

    private fun go() {
        val a = activity
        val todo = items.filter { !it.skip && it.path.isNotEmpty() }
        if (todo.isEmpty()) return clean()
        a.toast(org.fossify.commons.R.string.importing)
        ensureBackgroundThread {
            var calendars = 0
            var problems = 0
            val colours = PALETTE
            for ((i, it) in todo.withIndex()) {
                val id = it.into?.id ?: run {
                    val made = a.eventsHelper.insertOrUpdateCalendarSync(CalendarEntity(null, it.name, colours[(i + it.name.hashCode().and(0xff)) % colours.size]))
                    HouseholdCalendars.setLocalOnly(a, made, place == ShareSheet.Place.DEVICE)
                    HouseholdCalendars.setShare(a, made, if (place == ShareSheet.Place.FAMILY) share else Sharing.PRIVATE)
                    calendars++
                    made
                }
                a.config.addDisplayCalendar(id.toString())
                val result = IcsImporter(a).importEvents(path = it.path, defaultCalendarId = id, calDAVCalendarId = it.into?.caldavCalendarId ?: 0, overrideFileCalendars = true)
                if (result == IcsImporter.ImportResult.IMPORT_FAIL || result == IcsImporter.ImportResult.IMPORT_PARTIAL) problems++
            }
            clean()
            org.plentysoftware.connect.ConnectSync.soon(a, 2)
            a.runOnUiThread {
                a.toast(if (problems == 0) a.resources.getQuantityString(R.plurals.ci_done, todo.size, todo.size) else a.getString(R.string.ci_some_failed, problems))
                done()
            }
        }
    }

    private fun clean() {
        items.forEach { if (it.path.isNotEmpty()) File(it.path).delete() }
    }

    companion object {
        /** The biggest calendar file brought in (bigger isn't a calendar, and wouldn't fit in the phone's memory). */
        private const val MAX_BYTES = 50L * 1024 * 1024

        /** Colours for new calendars brought in from files (each can be changed after). */
        private val PALETTE = intArrayOf(
            0xFF7E57C2.toInt(), 0xFF1E88E5.toInt(), 0xFF26A69A.toInt(), 0xFF43A047.toInt(), 0xFFE53935.toInt(),
            0xFFFB8C00.toInt(), 0xFFC0A000.toInt(), 0xFFD81B60.toInt(), 0xFF5D4037.toInt(), 0xFF546E7A.toInt(),
        )
    }
}
