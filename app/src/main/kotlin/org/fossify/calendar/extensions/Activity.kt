package org.fossify.calendar.extensions

import android.app.Activity
import android.net.Uri
import org.fossify.calendar.BuildConfig
import org.fossify.calendar.activities.SimpleActivity
import org.fossify.calendar.dialogs.CustomEventRepeatIntervalDialog
import org.fossify.calendar.dialogs.ImportEventsDialog
import org.fossify.calendar.helpers.*
import org.fossify.calendar.models.Event
import org.fossify.commons.activities.BaseSimpleActivity
import org.fossify.commons.extensions.*
import org.fossify.commons.helpers.ensureBackgroundThread
import org.fossify.commons.models.RadioItem
import java.io.File
import java.io.FileOutputStream
import java.util.TreeSet

fun BaseSimpleActivity.shareEvents(ids: List<Long>, name: String? = null) {
    ensureBackgroundThread {
        val file = getTempFile()
        if (file == null) {
            toast(org.fossify.commons.R.string.unknown_error_occurred)
            return@ensureBackgroundThread
        }

        // a whole calendar can be thousands of events: read them a few hundred at a time
        val events = ArrayList<Event>()
        ids.chunked(500).forEach { events.addAll(eventsDB.getEventsOrTasksWithIds(it)) }
        if (events.isEmpty()) {
            toast(org.fossify.commons.R.string.no_items_found)
            return@ensureBackgroundThread
        }

        getFileOutputStream(file.toFileDirItem(this), true) {
            IcsExporter(this).exportEvents(it, events, false) { result ->
                if (result == IcsExporter.ExportResult.EXPORT_OK) {
                    // Plenty: as a QR code any phone's camera can read (or over Wi-Fi, Bluetooth or another app)
                    val text = try {
                        file.readText()
                    } catch (_: Exception) {
                        ""
                    }
                    val title = name ?: events.singleOrNull()?.title ?: resources.getQuantityString(org.fossify.calendar.R.plurals.co_bin_events, events.size, events.size)
                    runOnUiThread { org.plentysoftware.share.SendOnce(this, title, text, org.plentysoftware.share.PlentyFileProvider.file(this, file.name).apply { writeText(text) }, "text/calendar") }
                }
            }
        }
    }
}

/** Sends a copy of a whole calendar to someone (a QR code, Wi-Fi, Bluetooth or another app), as one .ics file. */
fun BaseSimpleActivity.shareCalendar(calendarId: Long, name: String) {
    ensureBackgroundThread {
        shareEvents(eventsDB.getEventAndTasksIdsByCalendar(calendarId), name)
    }
}

fun BaseSimpleActivity.getTempFile(): File? {
    val folder = File(cacheDir, "events")
    if (!folder.exists()) {
        if (!folder.mkdir()) {
            toast(org.fossify.commons.R.string.unknown_error_occurred)
            return null
        }
    }

    return File(folder, "events.ics")
}

fun Activity.showEventRepeatIntervalDialog(curSeconds: Int, callback: (minutes: Int) -> Unit) {
    hideKeyboard()
    val seconds = TreeSet<Int>()
    seconds.apply {
        add(0)
        add(DAY)
        add(WEEK)
        add(MONTH)
        add(YEAR)
        add(curSeconds)
    }

    val items = ArrayList<RadioItem>(seconds.size + 1)
    seconds.mapIndexedTo(items) { index, value ->
        RadioItem(index, getRepetitionText(value), value)
    }

    var selectedIndex = 0
    seconds.forEachIndexed { index, value ->
        if (value == curSeconds)
            selectedIndex = index
    }

    items.add(RadioItem(-1, getString(org.fossify.commons.R.string.custom)))

    org.plentysoftware.calendar.PlentyRadio(this, items, selectedIndex) {
        if (it == -1) {
            CustomEventRepeatIntervalDialog(this) {
                callback(it)
            }
        } else {
            callback(it as Int)
        }
    }
}

fun SimpleActivity.tryImportEventsFromFile(uri: Uri, callback: (Boolean) -> Unit = {}) {
    when (uri.scheme) {
        "file" -> showImportEventsDialog(uri.path!!, callback)
        "content" -> {
            val tempFile = getTempFile()
            if (tempFile == null) {
                toast(org.fossify.commons.R.string.unknown_error_occurred)
                return
            }

            try {
                // Plenty: closed when done, and no bigger than 50 MB (a calendar file never is; this stops a huge
                // or endless file another app hands over from filling the phone)
                contentResolver.openInputStream(uri)!!.use { input ->
                    FileOutputStream(tempFile).use { out ->
                        val buffer = ByteArray(16 * 1024)
                        var total = 0L
                        while (true) {
                            val n = input.read(buffer)
                            if (n < 0) break
                            total += n
                            if (total > 50L * 1024 * 1024) throw IllegalStateException(getString(org.fossify.commons.R.string.invalid_file_format))
                            out.write(buffer, 0, n)
                        }
                    }
                }
                showImportEventsDialog(tempFile.absolutePath, callback)
            } catch (e: Exception) {
                tempFile.delete()
                showErrorToast(e)
            }
        }

        else -> toast(org.fossify.commons.R.string.invalid_file_format)
    }
}

fun SimpleActivity.showImportEventsDialog(path: String, callback: (Boolean) -> Unit) {
    ImportEventsDialog(this, path, callback)
}
