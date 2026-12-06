package org.plentysoftware.calendar

import org.joda.time.LocalDate
import org.junit.Assert.assertEquals
import org.junit.Test
import java.util.Locale

/** 0.11: how calendars are grouped, what deleting one does, and the date at the top of the main screen. */
class CalendarRulesTest {
    private fun group(
        account: Boolean = false, ha: Boolean = false, link: Boolean = false, mirror: Boolean = false, theirs: Boolean = false,
        phoneOnly: Boolean = false, joined: Boolean = true, shared: Boolean = false,
    ) = CalendarStatus.groupOf(account, ha, link, mirror, theirs, phoneOnly, joined, shared)

    @Test
    fun yourCalendarOnTheServerIsAnAccountCalendar() = assertEquals(CalendarStatus.Group.ACCOUNT, group())

    @Test
    fun davxCalendarsAreAccountCalendars() = assertEquals(CalendarStatus.Group.ACCOUNT, group(account = true, phoneOnly = true, joined = false))

    @Test
    fun yoursSharedWithFamilyIsShared() = assertEquals(CalendarStatus.Group.SHARED, group(shared = true))

    @Test
    fun theirsSharedWithYouIsShared() = assertEquals(CalendarStatus.Group.SHARED, group(mirror = true, theirs = true))

    @Test
    fun yoursFromAnotherPhoneIsAnAccountCalendar() = assertEquals(CalendarStatus.Group.ACCOUNT, group(mirror = true))

    @Test
    fun linksAreLinkedEvenWhenTheHouseholdSharesThem() {
        assertEquals(CalendarStatus.Group.LINKED, group(link = true))
        assertEquals(CalendarStatus.Group.LINKED, group(link = true, mirror = true, theirs = true))
    }

    @Test
    fun homeAssistantHasItsOwnGroup() = assertEquals(CalendarStatus.Group.HOME_ASSISTANT, group(ha = true, mirror = true))

    @Test
    fun phoneOnlyOrNotJoinedIsLocal() {
        assertEquals(CalendarStatus.Group.LOCAL, group(phoneOnly = true))
        assertEquals(CalendarStatus.Group.LOCAL, group(joined = false))
        // a phone-only calendar marked shared before it was kept local is still local (it isn't sent)
        assertEquals(CalendarStatus.Group.LOCAL, group(phoneOnly = true, shared = true))
    }

    private fun what(account: Boolean = false, ha: Boolean = false, phoneLink: Boolean = false, fromServer: Boolean = false, first: Boolean = false, yourServerLink: Boolean = false) =
        CalendarDelete.whatOf(account, ha, phoneLink, fromServer, first, yourServerLink)

    @Test
    fun aLinkYouAddedOnTheServerIsRemovedThere() {
        assertEquals(CalendarDelete.What.REMOVE_SERVER_LINK, what(fromServer = true, yourServerLink = true))
        // someone else's link on the server can only be hidden
        assertEquals(CalendarDelete.What.HIDE, what(fromServer = true))
    }

    @Test
    fun howOftenAsTheServerSaysIt() {
        assertEquals("hourly", CalendarLinks.refreshWord(1))
        assertEquals("daily", CalendarLinks.refreshWord(24))
        assertEquals("weekly", CalendarLinks.refreshWord(168))
        assertEquals("daily", CalendarLinks.refreshWord(12))
    }

    @Test
    fun yourOwnCalendarsCanBeDeleted() = assertEquals(CalendarDelete.What.DELETE, what())

    @Test
    fun aLinkOnThisPhoneIsRemoved() = assertEquals(CalendarDelete.What.REMOVE_LINK, what(phoneLink = true))

    @Test
    fun othersCanOnlyBeHidden() {
        assertEquals(CalendarDelete.What.HIDE, what(account = true))
        assertEquals(CalendarDelete.What.HIDE, what(ha = true))
        assertEquals(CalendarDelete.What.HIDE, what(fromServer = true))
        assertEquals(CalendarDelete.What.HIDE, what(first = true))
    }

    @Test
    fun theFullDateReadsLikeSpeech() {
        assertEquals("5th of December 2026", CalendarDates.fullDate(LocalDate(2026, 12, 5), Locale.ENGLISH))
        assertEquals("1st of January 2027", CalendarDates.fullDate(LocalDate(2027, 1, 1), Locale.ENGLISH))
    }

    @Test
    fun ordinals() {
        val want = mapOf(1 to "1st", 2 to "2nd", 3 to "3rd", 4 to "4th", 11 to "11th", 12 to "12th", 13 to "13th", 21 to "21st", 22 to "22nd", 23 to "23rd", 30 to "30th", 31 to "31st")
        want.forEach { (day, text) -> assertEquals(text, CalendarDates.ordinal(day)) }
    }

    @Test
    fun aPasswordInALinkIsNeverShown() {
        assertEquals("https://me:••••@cal.example.org/a.ics", CalendarLinks.shown("https://me:secret@cal.example.org/a.ics"))
        assertEquals("https://cal.example.org/a.ics", CalendarLinks.shown("https://cal.example.org/a.ics"))
        assertEquals("https://me@cal.example.org/a.ics", CalendarLinks.shown("https://me@cal.example.org/a.ics"))
    }
}
