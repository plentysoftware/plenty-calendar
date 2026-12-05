package org.fossify.calendar

import org.fossify.calendar.extensions.hasDummyAlarm
import org.fossify.calendar.jobs.AppStartupWorker
import org.fossify.commons.FossifyApp

class App : FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        // Plenty: Settings > Move your data
        org.plentysoftware.share.PlentyData.app = org.plentysoftware.calendar.CalendarData
        org.plentysoftware.calendar.CalendarBin.register()
        org.plentysoftware.calendar.CalendarDelete.register()
        // Plenty Connect: background sync at the phone's interval (the same for every Plenty app), soon after changes
        org.plentysoftware.connect.ConnectSync.register(this) { c, force, done -> org.plentysoftware.calendar.CalendarSync.maybeSync(c, force, done) }
        org.plentysoftware.connect.Connect.onLeft = { c -> org.plentysoftware.calendar.HouseholdCalendars.forget(c, org.plentysoftware.connect.Connect.client(c)) }
        org.plentysoftware.welcome.PlentyWelcome.connectKinds = listOf(org.plentysoftware.calendar.CalendarSync.EVENTS to getString(R.string.cs_sync_events))
        if (!hasDummyAlarm()) {
            AppStartupWorker.start(this)
        }
    }
}
