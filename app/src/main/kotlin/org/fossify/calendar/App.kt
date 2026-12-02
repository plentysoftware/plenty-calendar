package org.fossify.calendar

import org.fossify.calendar.extensions.hasDummyAlarm
import org.fossify.calendar.jobs.AppStartupWorker
import org.fossify.commons.FossifyApp

class App : FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        // Plenty: Settings > Move your data
        family.plenty.share.PlentyData.app = family.plenty.calendar.CalendarData
        family.plenty.calendar.CalendarBin.register()
        // Plenty Connect: background sync at the phone's interval (the same for every Plenty app), soon after changes
        family.plenty.connect.ConnectSync.register(this) { c, force, done -> family.plenty.calendar.CalendarSync.maybeSync(c, force, done) }
        family.plenty.connect.Connect.onLeft = { c -> family.plenty.calendar.HouseholdCalendars.forget(c, family.plenty.connect.Connect.client(c)) }
        family.plenty.welcome.PlentyWelcome.connectKinds = listOf(family.plenty.calendar.CalendarSync.EVENTS to getString(R.string.cs_sync_events))
        if (!hasDummyAlarm()) {
            AppStartupWorker.start(this)
        }
    }
}
