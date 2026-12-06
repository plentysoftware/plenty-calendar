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
        org.plentysoftware.settings.PlentySettingsFile.addFile("plenty_calendar_ui", defaults = mapOf("month_full" to true))
        org.plentysoftware.settings.PlentySettingsFile.addFile("plenty_calendar_android_store", defaults = mapOf("on" to false))
        // Calendar's own settings in the shared file (Fossify's Config), each with its default, so every one reaches a
        // new phone (calendars picked by this phone's numbers for them stay out: they'd mean other calendars there)
        org.plentysoftware.settings.PlentySettingsFile.addDefaults(
            org.plentysoftware.settings.PlentySettingsFile.MAIN_FILE, mapOf(
                org.fossify.calendar.helpers.WEEK_NUMBERS to false,
                org.fossify.calendar.helpers.START_WEEKLY_AT to 7,
                org.fossify.calendar.helpers.START_WEEK_WITH_CURRENT_DAY to false,
                org.fossify.calendar.helpers.SHOW_MIDNIGHT_SPANNING_EVENTS_AT_TOP to true,
                org.fossify.calendar.helpers.ALLOW_CUSTOMIZE_DAY_COUNT to true,
                org.fossify.calendar.helpers.VIBRATE to false,
                org.fossify.calendar.helpers.VIEW to org.fossify.calendar.helpers.MONTHLY_VIEW,
                org.fossify.calendar.helpers.DISPLAY_PAST_EVENTS to org.fossify.commons.helpers.DAY_MINUTES,
                org.fossify.calendar.helpers.LIST_WIDGET_VIEW_TO_OPEN to org.fossify.calendar.helpers.DAILY_VIEW,
                org.fossify.calendar.helpers.REMINDER_AUDIO_STREAM to android.media.AudioManager.STREAM_NOTIFICATION,
                org.fossify.calendar.helpers.REPLACE_DESCRIPTION to false,
                org.fossify.calendar.helpers.DISPLAY_DESCRIPTION to true,
                org.fossify.calendar.helpers.SHOW_GRID to false,
                org.fossify.calendar.helpers.LOOP_REMINDERS to false,
                org.fossify.calendar.helpers.DIM_PAST_EVENTS to true,
                org.fossify.calendar.helpers.DIM_COMPLETED_TASKS to true,
                org.fossify.calendar.helpers.USE_PREVIOUS_EVENT_REMINDERS to true,
                org.fossify.calendar.helpers.DEFAULT_REMINDER_1 to 10,
                org.fossify.calendar.helpers.DEFAULT_REMINDER_2 to org.fossify.calendar.helpers.REMINDER_OFF,
                org.fossify.calendar.helpers.DEFAULT_REMINDER_3 to org.fossify.calendar.helpers.REMINDER_OFF,
                org.fossify.calendar.helpers.PULL_TO_REFRESH to false,
                org.fossify.calendar.helpers.DEFAULT_START_TIME to org.fossify.calendar.helpers.DEFAULT_START_TIME_NEXT_FULL_HOUR,
                org.fossify.calendar.helpers.DEFAULT_DURATION to 0,
                org.fossify.calendar.helpers.ALLOW_CHANGING_TIME_ZONES to false,
                org.fossify.calendar.helpers.HIGHLIGHT_WEEKENDS to false,
                org.fossify.calendar.helpers.HIGHLIGHT_WEEKENDS_COLOR to getColor(R.color.red_text),
                org.fossify.calendar.helpers.ALLOW_CREATING_TASKS to true,
                org.fossify.calendar.helpers.WEEKLY_VIEW_DAYS to 7,
            )
        )
        // this phone's own: calendars picked by this phone's numbers for them, files and sounds on this phone, and when
        // it last backed up (they'd mean something else, or nothing, on another phone)
        org.plentysoftware.settings.PlentySettingsFile.phoneOnly(
            org.plentysoftware.settings.PlentySettingsFile.MAIN_FILE,
            org.fossify.calendar.helpers.DISPLAY_CALENDARS, org.fossify.calendar.helpers.QUICK_FILTER_CALENDARS,
            org.fossify.calendar.helpers.HOLIDAY_PATHS, org.fossify.calendar.helpers.CALDAV_SYNC,
            org.fossify.calendar.helpers.CALDAV_SYNCED_CALENDAR_IDS, org.fossify.calendar.helpers.LAST_USED_CALDAV_CALENDAR,
            org.fossify.calendar.helpers.LAST_USED_LOCAL_CALENDAR_ID, org.fossify.calendar.helpers.LAST_USED_IGNORE_CALENDARS_STATE,
            org.fossify.calendar.helpers.DEFAULT_CALENDAR_ID, org.fossify.calendar.helpers.LAST_SOUND_URI,
            org.fossify.calendar.helpers.LAST_EXPORT_PATH, org.fossify.calendar.helpers.AUTO_BACKUP_CALENDARS,
            org.fossify.calendar.helpers.LAST_AUTO_BACKUP_TIME,
        )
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
