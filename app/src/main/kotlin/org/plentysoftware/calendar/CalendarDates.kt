package org.plentysoftware.calendar

import org.joda.time.LocalDate
import java.util.Locale

/** Dates written out in words, as the top of the main screen shows today: "5th of December 2026". */
object CalendarDates {
    fun fullDate(date: LocalDate, locale: Locale = Locale.getDefault()): String {
        val month = java.text.DateFormatSymbols(locale).months[date.monthOfYear - 1]
        return "${ordinal(date.dayOfMonth)} of $month ${date.year}"
    }

    /** 1st, 2nd, 3rd, 4th … 11th, 12th, 13th … 21st, 22nd, 23rd … 31st. */
    fun ordinal(day: Int): String {
        val suffix = if (day % 100 in 11..13) "th" else when (day % 10) {
            1 -> "st"
            2 -> "nd"
            3 -> "rd"
            else -> "th"
        }
        return "$day$suffix"
    }
}
