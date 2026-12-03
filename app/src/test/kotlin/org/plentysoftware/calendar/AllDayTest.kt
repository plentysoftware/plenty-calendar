package org.plentysoftware.calendar

import org.joda.time.DateTime
import org.joda.time.DateTimeZone
import org.junit.Assert.assertEquals
import org.junit.Test

class AllDayTest {
    private val brisbane = DateTimeZone.forID("Australia/Brisbane")
    private val newYork = DateTimeZone.forID("America/New_York")
    private val utc = DateTimeZone.UTC

    private fun midnight(y: Int, m: Int, d: Int, z: DateTimeZone) = DateTime(y, m, d, 0, 0, z).millis / 1000
    private fun noon(y: Int, m: Int, d: Int, z: DateTimeZone) = DateTime(y, m, d, 12, 0, z).millis / 1000
    private fun utcDay(y: Int, m: Int, d: Int) = DateTime(y, m, d, 0, 0, utc).millis

    @Test
    fun aDayInBrisbaneGoesAsThatDayInUtc() {
        // 4 Dec, Brisbane midnight is 3 Dec 14:00 UTC: the server must still see 4 Dec
        assertEquals(utcDay(2026, 12, 4), AllDay.toWire(midnight(2026, 12, 4, brisbane), brisbane))
        assertEquals(utcDay(2026, 12, 6), AllDay.toWire(noon(2026, 12, 6, brisbane), brisbane))
    }

    @Test
    fun aDayInNewYorkGoesAsThatDayInUtc() {
        assertEquals(utcDay(2026, 7, 4), AllDay.toWire(midnight(2026, 7, 4, newYork), newYork))
        assertEquals(utcDay(2026, 7, 4), AllDay.toWire(noon(2026, 7, 4, newYork), newYork))
    }

    @Test
    fun theServersDayComesBackAsThatDayHere() {
        assertEquals(midnight(2026, 12, 4, brisbane), AllDay.fromWire(utcDay(2026, 12, 4), null, false, brisbane))
        assertEquals(noon(2026, 12, 6, brisbane), AllDay.fromWire(utcDay(2026, 12, 6), null, true, brisbane))
        // west of UTC too (midnight UTC is the evening before there)
        assertEquals(midnight(2026, 7, 4, newYork), AllDay.fromWire(utcDay(2026, 7, 4), null, false, newYork))
    }

    @Test
    fun theOldWayFromABrisbanePhoneIsReadInItsTimeZone() {
        // before 0.10 a Brisbane phone sent its own midnight and noon
        val start = midnight(2026, 12, 4, brisbane) * 1000
        val end = noon(2026, 12, 4, brisbane) * 1000
        assertEquals(midnight(2026, 12, 4, brisbane), AllDay.fromWire(start, "Australia/Brisbane", false, brisbane))
        assertEquals(noon(2026, 12, 4, brisbane), AllDay.fromWire(end, "Australia/Brisbane", true, brisbane))
        // and on a phone in New York, still 4 Dec
        assertEquals(midnight(2026, 12, 4, newYork), AllDay.fromWire(start, "Australia/Brisbane", false, newYork))
    }

    @Test
    fun thereAndBackIsTheSameDay() {
        for (z in listOf(brisbane, newYork, utc, DateTimeZone.forID("Pacific/Auckland"), DateTimeZone.forID("Asia/Kolkata"))) {
            val start = midnight(2027, 3, 1, z)
            val end = noon(2027, 3, 3, z)
            assertEquals(start, AllDay.fromWire(AllDay.toWire(start, z), "", false, z))
            assertEquals(end, AllDay.fromWire(AllDay.toWire(end, z), "", true, z))
        }
    }

    @Test
    fun aBrokenTimeZoneIsThePhones() {
        assertEquals(brisbane, AllDay.zone("Not/AZone", brisbane))
        assertEquals(brisbane, AllDay.zone("", brisbane))
    }
}
