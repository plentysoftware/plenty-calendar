package org.plentysoftware.calendar

import android.content.ContentProviderOperation
import android.content.ContentValues
import android.content.Context
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Handler
import android.os.HandlerThread
import android.provider.CalendarContract
import android.provider.CalendarContract.Calendars
import android.provider.CalendarContract.Events
import androidx.core.content.ContextCompat
import org.fossify.calendar.extensions.config
import org.fossify.calendar.extensions.eventsDB
import org.fossify.calendar.extensions.eventsHelper
import org.fossify.calendar.helpers.Parser
import org.fossify.calendar.helpers.TYPE_EVENT
import org.fossify.calendar.models.Event
import org.joda.time.DateTimeZone
import org.joda.time.LocalDate
import org.joda.time.format.DateTimeFormat
import java.security.MessageDigest

/**
 * "Show in other apps" (Settings › Calendar › Calendars): every calendar you see in Plenty Calendar, written to
 * Android's own calendar store too, read only, so Plenty Clock's next event and "skip public holidays", widgets and
 * other apps see them. Your own, the household's, other people's shared with you, Home Assistant's, calendar links,
 * holidays (all-day events, in the "Holidays" calendar) and birthdays. Calendars from phone accounts (DAVx⁵, Google)
 * are in Android's store already and aren't copied.
 *
 * Plenty Calendar stays where they're kept: the copies are under a calendar account of their own ("Plenty Calendar",
 * on this phone only, never synced anywhere by Android), can't be changed by other apps, and are brought up to date a
 * few seconds after anything changes here. Turning it off takes them all out again. Off until you turn it on (it
 * needs the calendar permission, and it lets any app with that permission read your calendars).
 */
object AndroidCalendars {
    private const val PREFS = "plenty_calendar_android_store"
    private const val ON = "on"
    private const val DAY = 86_400_000L
    private const val BATCH = 200

    private val thread by lazy { HandlerThread("plenty-android-calendars").apply { start() } }
    private val handler by lazy { Handler(thread.looper) }
    private val run = Runnable { app?.let { mirrorNow(it) } }
    @Volatile
    private var app: Context? = null

    private fun prefs(c: Context) = c.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    fun permitted(c: Context) =
        ContextCompat.checkSelfPermission(c, android.Manifest.permission.WRITE_CALENDAR) == PackageManager.PERMISSION_GRANTED &&
            ContextCompat.checkSelfPermission(c, android.Manifest.permission.READ_CALENDAR) == PackageManager.PERMISSION_GRANTED

    fun isOn(c: Context) = prefs(c).getBoolean(ON, false) && permitted(c)

    fun turnOn(c: Context) {
        prefs(c).edit().putBoolean(ON, true).apply()
        soon(c, 0)
    }

    fun turnOff(c: Context) {
        prefs(c).edit().putBoolean(ON, false).apply()
        val context = c.applicationContext
        handler.removeCallbacks(run)
        handler.post { removeAll(context) }
    }

    /** Something changed here: bring Android's copies up to date in a few seconds (many changes at once: one go). */
    fun soon(c: Context, delayMs: Long = 4_000) {
        if (!prefs(c).getBoolean(ON, false)) return
        app = c.applicationContext
        handler.removeCallbacks(run)
        handler.postDelayed(run, delayMs)
    }

    /** The account the copies are kept under: this app's own (a debug build has its own, so the two never mix). */
    fun accountName(c: Context) = if (c.packageName.endsWith(".debug")) "Plenty Calendar (debug)" else "Plenty Calendar"

    /** Whether a calendar in Android's store is one of these copies (so it's never shown as a phone account's calendar). */
    fun isOurs(c: Context, accountName: String?, accountType: String?) =
        accountType == CalendarContract.ACCOUNT_TYPE_LOCAL && (accountName == "Plenty Calendar" || accountName == "Plenty Calendar (debug)" || accountName == accountName(c))

    private fun asApp(c: Context, uri: Uri): Uri = uri.buildUpon()
        .appendQueryParameter(CalendarContract.CALLER_IS_SYNCADAPTER, "true")
        .appendQueryParameter(Calendars.ACCOUNT_NAME, accountName(c))
        .appendQueryParameter(Calendars.ACCOUNT_TYPE, CalendarContract.ACCOUNT_TYPE_LOCAL)
        .build()

    private fun key(id: Long) = "plenty:$id"

    /** Every copy out again (turned off, or the permission was taken away). */
    private fun removeAll(c: Context) {
        try {
            c.contentResolver.delete(
                asApp(c, Calendars.CONTENT_URI),
                "${Calendars.ACCOUNT_NAME} = ? AND ${Calendars.ACCOUNT_TYPE} = ?",
                arrayOf(accountName(c), CalendarContract.ACCOUNT_TYPE_LOCAL),
            )
        } catch (_: Exception) {
        }
    }

    /**
     * The event here that a copy in Android's store is of (another app opened it: content://com.android.calendar/events/<id>),
     * or null if it isn't one of Plenty Calendar's copies. Off the main thread.
     */
    fun localIdOf(c: Context, contractId: Long): Long? = try {
        c.contentResolver.query(
            android.content.ContentUris.withAppendedId(Events.CONTENT_URI, contractId),
            arrayOf(Events.SYNC_DATA1, Events.ACCOUNT_NAME, Events.ACCOUNT_TYPE), null, null, null,
        )?.use { cur ->
            if (cur.moveToFirst() && isOurs(c, cur.getString(1), cur.getString(2))) cur.getString(0)?.toLongOrNull() else null
        }
    } catch (_: Exception) {
        null
    }

    private class Copy(val id: Long, val name: String?, val colour: Int, val visible: Int)

    /** Brings Android's copies up to date now. Off the main thread. */
    fun mirrorNow(c: Context) {
        if (!prefs(c).getBoolean(ON, false)) return
        if (!permitted(c)) return
        try {
            sync(c)
        } catch (_: Exception) {
            // Android's store said no (a full disk, a store that's off): tried again at the next change
        }
    }

    private fun sync(c: Context) {
        val resolver = c.contentResolver
        val shownIds = c.config.displayCalendars
        val calendars = c.eventsHelper.getCalendarsSync().filter { !it.isSyncedCalendar() && it.id != null }
        // the copies there now, by this app's calendar
        val copies = HashMap<String, Copy>()
        resolver.query(
            Calendars.CONTENT_URI, arrayOf(Calendars._ID, Calendars.NAME, Calendars.CALENDAR_DISPLAY_NAME, Calendars.CALENDAR_COLOR, Calendars.VISIBLE),
            "${Calendars.ACCOUNT_NAME} = ? AND ${Calendars.ACCOUNT_TYPE} = ?", arrayOf(accountName(c), CalendarContract.ACCOUNT_TYPE_LOCAL), null,
        )?.use { cur ->
            while (cur.moveToNext()) {
                val name = cur.getString(1) ?: continue
                copies[name] = Copy(cur.getLong(0), cur.getString(2), cur.getInt(3), cur.getInt(4))
            }
        }
        val wanted = calendars.associateBy { key(it.id!!) }
        // calendars gone here: their copies (and their events) go
        copies.filterKeys { it !in wanted }.values.forEach { copy ->
            resolver.delete(asApp(c, ContentUris.withId(Calendars.CONTENT_URI, copy.id)), null, null)
        }
        val events = c.eventsDB.getAllEvents().filter { it.type == TYPE_EVENT && it.id != null }.groupBy { it.calendarId }
        for ((k, cal) in wanted) {
            // shown or hidden the way it is here (the Calendars panel's tick boxes)
            val visible = if (cal.id.toString() in shownIds) 1 else 0
            val title = cal.getDisplayTitle()
            val have = copies[k]
            val calId = if (have == null) {
                val v = ContentValues().apply {
                    put(Calendars.ACCOUNT_NAME, accountName(c))
                    put(Calendars.ACCOUNT_TYPE, CalendarContract.ACCOUNT_TYPE_LOCAL)
                    put(Calendars.NAME, k)
                    put(Calendars.CALENDAR_DISPLAY_NAME, title)
                    put(Calendars.CALENDAR_COLOR, cal.color)
                    put(Calendars.CALENDAR_ACCESS_LEVEL, Calendars.CAL_ACCESS_READ)
                    put(Calendars.OWNER_ACCOUNT, accountName(c))
                    put(Calendars.VISIBLE, visible)
                    put(Calendars.SYNC_EVENTS, 1)
                    put(Calendars.CALENDAR_TIME_ZONE, DateTimeZone.getDefault().id)
                }
                resolver.insert(asApp(c, Calendars.CONTENT_URI), v)?.let { ContentUris.parseId(it) } ?: continue
            } else {
                if (have.name != title || have.colour != cal.color || have.visible != visible) {
                    resolver.update(asApp(c, ContentUris.withId(Calendars.CONTENT_URI, have.id)), ContentValues().apply {
                        put(Calendars.CALENDAR_DISPLAY_NAME, title)
                        put(Calendars.CALENDAR_COLOR, cal.color)
                        put(Calendars.VISIBLE, visible)
                    }, null, null)
                }
                have.id
            }
            syncEvents(c, calId, events[cal.id].orEmpty())
        }
    }

    /** One calendar's events: added, changed and removed as they are here (each copy remembers which event and how it looked). */
    private fun syncEvents(c: Context, calId: Long, events: List<Event>) {
        val resolver = c.contentResolver
        val there = HashMap<String, Pair<Long, String?>>()
        resolver.query(
            Events.CONTENT_URI, arrayOf(Events._ID, Events.SYNC_DATA1, Events.SYNC_DATA2),
            "${Events.CALENDAR_ID} = ?", arrayOf(calId.toString()), null,
        )?.use { cur ->
            while (cur.moveToNext()) {
                val id = cur.getString(1)
                if (id == null) {
                    // not one of ours (can't be: the calendar is read only), so it goes
                    there["?" + cur.getLong(0)] = cur.getLong(0) to null
                } else there[id] = cur.getLong(0) to cur.getString(2)
            }
        }
        val ops = ArrayList<ContentProviderOperation>()
        val seen = HashSet<String>()
        for (e in events) {
            val values = try {
                values(e, calId)
            } catch (_: Exception) {
                continue
            }
            val id = e.id.toString()
            seen.add(id)
            val print = print(values)
            values.put(Events.SYNC_DATA1, id)
            values.put(Events.SYNC_DATA2, print)
            val have = there[id]
            when {
                have == null -> ops.add(ContentProviderOperation.newInsert(asApp(c, Events.CONTENT_URI)).withValues(values).build())
                have.second != print -> ops.add(ContentProviderOperation.newUpdate(asApp(c, ContentUris.withId(Events.CONTENT_URI, have.first))).withValues(values).build())
            }
            if (ops.size >= BATCH) flush(c, ops)
        }
        there.filterKeys { it !in seen }.values.forEach { (rowId, _) ->
            ops.add(ContentProviderOperation.newDelete(asApp(c, ContentUris.withId(Events.CONTENT_URI, rowId))).build())
            if (ops.size >= BATCH) flush(c, ops)
        }
        flush(c, ops)
    }

    private fun flush(c: Context, ops: ArrayList<ContentProviderOperation>) {
        if (ops.isEmpty()) return
        try {
            c.contentResolver.applyBatch(CalendarContract.AUTHORITY, ops)
        } catch (_: Exception) {
        }
        ops.clear()
    }

    /** What an event looks like in Android's store. All-day days are midnight UTC, the end the day after (as Android keeps them). */
    private fun values(e: Event, calId: Long) = ContentValues().apply {
        put(Events.CALENDAR_ID, calId)
        put(Events.TITLE, e.title)
        put(Events.DESCRIPTION, e.description)
        put(Events.EVENT_LOCATION, e.location)
        put(Events.STATUS, Events.STATUS_CONFIRMED)
        put(Events.HAS_ALARM, 0) // reminders come from Plenty Calendar, never twice
        val allDay = e.getIsAllDay()
        val rule = if (e.repeatInterval > 0) Parser().getRepeatCode(e) else ""
        if (allDay) {
            val start = AllDay.toWire(e.startTS)
            val end = maxOf(AllDay.toWire(e.endTS), start) + DAY
            put(Events.ALL_DAY, 1)
            put(Events.EVENT_TIMEZONE, "UTC")
            put(Events.DTSTART, start)
            if (rule.isEmpty()) {
                put(Events.DTEND, end)
                putNull(Events.DURATION)
            } else {
                putNull(Events.DTEND)
                put(Events.DURATION, "P${(end - start) / DAY}D")
            }
        } else {
            put(Events.ALL_DAY, 0)
            put(Events.EVENT_TIMEZONE, e.getTimeZoneString())
            put(Events.DTSTART, e.startTS * 1000)
            if (rule.isEmpty()) {
                put(Events.DTEND, maxOf(e.endTS, e.startTS) * 1000)
                putNull(Events.DURATION)
            } else {
                putNull(Events.DTEND)
                put(Events.DURATION, "P${maxOf(0L, e.endTS - e.startTS)}S")
            }
        }
        if (rule.isEmpty()) {
            putNull(Events.RRULE)
            putNull(Events.EXDATE)
        } else {
            put(Events.RRULE, rule)
            val skipped = exDates(e, allDay)
            if (skipped.isEmpty()) putNull(Events.EXDATE) else put(Events.EXDATE, skipped)
        }
    }

    /** The days a repeating event skips: as dates (all day) or the start time on that day, in UTC. */
    private fun exDates(e: Event, allDay: Boolean): String {
        val days = e.repetitionExceptions.filter { it.length == 8 && it.all(Char::isDigit) }
        if (days.isEmpty()) return ""
        if (allDay) return days.joinToString(",")
        val zone = AllDay.zone(e.getTimeZoneString())
        val start = org.joda.time.DateTime(e.startTS * 1000, zone)
        val utc = DateTimeFormat.forPattern("yyyyMMdd'T'HHmmss'Z'").withZoneUTC()
        return days.mapNotNull { d ->
            try {
                val day = LocalDate.parse(d, DateTimeFormat.forPattern("yyyyMMdd"))
                utc.print(day.toDateTime(start.toLocalTime(), zone))
            } catch (_: Exception) {
                null
            }
        }.joinToString(",")
    }

    /** A short fingerprint of what's written, so an unchanged event isn't written again. */
    private fun print(v: ContentValues): String {
        val text = v.keySet().sorted().joinToString("\u0001") { k -> k + "=" + v.get(k) }
        return MessageDigest.getInstance("SHA-256").digest(text.toByteArray()).take(12).joinToString("") { "%02x".format(it) }
    }

    private object ContentUris {
        fun withId(uri: Uri, id: Long): Uri = android.content.ContentUris.withAppendedId(uri, id)
        fun parseId(uri: Uri): Long = android.content.ContentUris.parseId(uri)
    }
}
