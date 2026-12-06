package org.plentysoftware.calendar

import android.content.Context
import android.content.Intent
import org.plentysoftware.share.PlentyDataSource
import org.plentysoftware.share.PlentyExport
import org.plentysoftware.share.PlentyFileProvider
import org.fossify.calendar.R
import org.fossify.calendar.activities.MainActivity
import org.fossify.calendar.extensions.eventsHelper
import org.fossify.calendar.helpers.IcsExporter
import java.io.ByteArrayOutputStream
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit

/**
 * Move your data for Plenty Calendar: every event and task in every calendar, as one .ics file (any calendar
 * app can read it). Bringing a .ics in opens the calendar's own import, where you pick which calendar it
 * goes into.
 */
object CalendarData : PlentyDataSource {
    override val appName = "Plenty Calendar"
    override val kind = "calendar"

    override fun export(context: Context): PlentyExport {
        val helper = context.eventsHelper
        val calendars = helper.getCalendarsSync().mapNotNull { it.id }
        val events = helper.getEventsToExport(calendars, exportEvents = true, exportTasks = true, exportPastEntries = true)
        if (events.isEmpty()) throw IllegalStateException(context.getString(org.fossify.commons.R.string.no_entries_for_exporting))
        val out = ByteArrayOutputStream()
        val done = CountDownLatch(1)
        var ok = true
        IcsExporter(context).exportEvents(out, events, showExportingToast = false) { result ->
            ok = result != IcsExporter.ExportResult.EXPORT_FAIL
            done.countDown()
        }
        done.await(2, TimeUnit.MINUTES)
        if (!ok) throw IllegalStateException(context.getString(org.fossify.commons.R.string.exporting_failed))
        return PlentyExport("plenty-calendar-" + SimpleDateFormat("yyyy-MM-dd-HHmm", Locale.US).format(Date()) + ".ics", "text/calendar", out.toByteArray())
    }

    override fun import(context: Context, bytes: ByteArray, name: String?): String? {
        val text = bytes.toString(Charsets.UTF_8)
        if (!text.trimStart().startsWith("BEGIN:VCALENDAR")) throw IllegalArgumentException(context.getString(R.string.cs_not_ics))
        val file = PlentyFileProvider.file(context, "import.ics").apply { writeBytes(bytes) }
        // marked as the app's own: the main screen refuses links into the app's own files from other apps, and
        // without the mark a plain .ics brought in from Your data was refused ("An unknown error occurred")
        context.startActivity(
            org.plentysoftware.security.PlentyInside.mark(
                Intent(context, MainActivity::class.java)
                    .setAction(Intent.ACTION_VIEW)
                    .setDataAndType(PlentyFileProvider.uri(context, file), "text/calendar")
                    .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
            )
        )
        return null
    }

    override fun importText(context: Context, text: String): String? =
        if (text.trimStart().startsWith("BEGIN:VCALENDAR")) import(context, text.toByteArray(), null) else null
}
