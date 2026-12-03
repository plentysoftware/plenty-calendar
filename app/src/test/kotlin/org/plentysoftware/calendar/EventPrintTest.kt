package org.plentysoftware.calendar

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class EventPrintTest {
    private val dinner = listOf<Any?>(1_700_000_000L, 1_700_003_600L, false, "Dinner at Nan's", "Nan's", "")

    @Test
    fun theSameEventLooksTheSame() {
        assertEquals(EventPrint.of(dinner), EventPrint.of(dinner.toList()))
        assertTrue(EventPrint.matches(EventPrint.of(dinner), dinner))
    }

    @Test
    fun anyChangeIsNoticed() {
        val moved = dinner.toMutableList().apply { this[0] = 1_700_000_060L }
        assertNotEquals(EventPrint.of(dinner), EventPrint.of(moved))
        assertFalse(EventPrint.matches(EventPrint.of(dinner), moved))
    }

    @Test
    fun fingerprintsFromBeforeStillMatch() {
        // what 0.8.1 stored: Java's hashCode of the same parts joined
        val old = dinner.joinToString("\u0000").hashCode().toString()
        assertTrue(EventPrint.matches(old, dinner))
        assertFalse(EventPrint.matches(old, dinner.toMutableList().apply { this[3] = "Lunch at Nan's" }))
        assertFalse(EventPrint.matches("", dinner))
    }

    @Test
    fun eventsTheOldWayMixedUpAreToldApart() {
        // "Aa" and "BB" have the same Java hashCode: the old fingerprint couldn't tell these apart
        val a = listOf<Any?>("Aa")
        val b = listOf<Any?>("BB")
        assertEquals(a.joinToString("\u0000").hashCode(), b.joinToString("\u0000").hashCode())
        assertNotEquals(EventPrint.of(a), EventPrint.of(b))
    }
}
