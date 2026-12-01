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
        if (!hasDummyAlarm()) {
            AppStartupWorker.start(this)
        }
    }
}
