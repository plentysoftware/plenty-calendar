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
        // Calendar's own settings files, in settings files, Export everything and Move with the shared one: the main
        // screen's month (full or small) and Show in other apps. (Calendar links stay out: each names a calendar by
        // this phone's number for it, which means another calendar on a new phone.)
        org.plentysoftware.settings.PlentySettingsFile.addFile("plenty_calendar_ui")
        org.plentysoftware.settings.PlentySettingsFile.addFile("plenty_calendar_android_store")
        // Settings › Make it yours: the widgets; Settings › Permissions: what each one is for, in Calendar's words
        org.plentysoftware.settings.SharedPages.makeItYoursExtras = { c -> org.plentysoftware.calendar.CalendarOptions.widgetSections(c) }
        org.plentysoftware.settings.PlentyPermissions.why = mapOf(
            org.plentysoftware.settings.PlentyPermissions.CALENDAR to getString(R.string.cp_why_calendar),
            org.plentysoftware.settings.PlentyPermissions.CONTACTS to getString(R.string.cp_why_contacts),
            org.plentysoftware.settings.PlentyPermissions.NOTIFICATIONS to getString(R.string.cp_why_notifications),
        )
        // Settings › Plenty Connect › Other ways to sync: your calendars with your other phone, or through a folder
        org.plentysoftware.sync.PlentySync.register(this, org.plentysoftware.calendar.CalendarPhoneSync)
        // Show in other apps: catch up on anything that changed while the app was closed
        org.plentysoftware.calendar.AndroidCalendars.soon(this, 15_000)
        if (!hasDummyAlarm()) {
            AppStartupWorker.start(this)
        }
    }
}
