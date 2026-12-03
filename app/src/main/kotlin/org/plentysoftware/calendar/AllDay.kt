package org.plentysoftware.calendar

import org.joda.time.DateTimeZone
import org.joda.time.LocalDate

/**
 * All-day days between this phone and Plenty Connect.
 *
 * The phone keeps an all-day event as its own midnight on the first day ([Event.startTS]) and its own noon on the last
 * day ([Event.endTS]), in seconds. The server keeps both days as midnight UTC, in ms, the last day included: its
 * .ics (which ends the event the day after), its web page, Home Assistant and calendar links all read it that way.
 * Phones before Calendar 0.10 sent their own midnight and noon instead, so a day from the server that isn't midnight
 * UTC is read in the time zone it was sent with.
 */
object AllDay {
    private const val DAY = 86_400_000L

    fun zone(tz: String?, phone: DateTimeZone = DateTimeZone.getDefault()): DateTimeZone = try {
        if (tz.isNullOrBlank()) phone else DateTimeZone.forID(tz)
    } catch (_: Exception) {
        phone
    }

    /** The phone's day ([ts], seconds) as the server keeps it: midnight UTC that day, in ms. */
    fun toWire(ts: Long, phone: DateTimeZone = DateTimeZone.getDefault()): Long =
        LocalDate(ts * 1000, phone).toDateTimeAtStartOfDay(DateTimeZone.UTC).millis

    /** The server's day ([ms]) as the phone keeps it: its midnight (the first day) or noon ([end]: the last day), in seconds. */
    fun fromWire(ms: Long, tz: String?, end: Boolean, phone: DateTimeZone = DateTimeZone.getDefault()): Long {
        val day = if (Math.floorMod(ms, DAY) == 0L) LocalDate(ms, DateTimeZone.UTC) else LocalDate(ms, zone(tz, phone))
        val at = day.toDateTimeAtStartOfDay(phone)
        return (if (end) at.withHourOfDay(12) else at).millis / 1000
    }
}
