package family.plenty.calendar

import android.content.Intent
import android.media.AudioManager
import family.plenty.settings.SettingsPage
import family.plenty.settings.SettingsRow
import family.plenty.settings.SettingsSection
import family.plenty.share.PlentyProtect
import org.fossify.calendar.R
import org.fossify.calendar.activities.ManageCalendarsActivity
import org.fossify.calendar.activities.SimpleActivity
import org.fossify.calendar.activities.WidgetListConfigureActivity
import org.fossify.calendar.dialogs.ExportEventsDialog
import org.fossify.calendar.dialogs.ManageAutomaticBackupsDialog
import org.fossify.calendar.dialogs.ManageSyncedCalendarsDialog
import org.fossify.calendar.dialogs.SelectCalendarDialog
import org.fossify.calendar.dialogs.SelectCalendarsDialog
import org.fossify.calendar.extensions.calDAVHelper
import org.fossify.calendar.extensions.calendarsDB
import org.fossify.calendar.extensions.cancelScheduledAutomaticBackup
import org.fossify.calendar.extensions.config
import org.fossify.calendar.extensions.eventsDB
import org.fossify.calendar.extensions.eventsHelper
import org.fossify.calendar.extensions.getSyncedCalDAVCalendars
import org.fossify.calendar.extensions.scheduleNextAutomaticBackup
import org.fossify.calendar.extensions.tryImportEventsFromFile
import org.fossify.calendar.extensions.updateWidgets
import org.fossify.calendar.helpers.DAILY_VIEW
import org.fossify.calendar.helpers.DEFAULT_START_TIME_CURRENT_TIME
import org.fossify.calendar.helpers.DEFAULT_START_TIME_NEXT_FULL_HOUR
import org.fossify.calendar.helpers.EVENTS_LIST_VIEW
import org.fossify.calendar.helpers.IcsExporter
import org.fossify.calendar.helpers.LAST_VIEW
import org.fossify.calendar.helpers.MONTHLY_DAILY_VIEW
import org.fossify.calendar.helpers.MONTHLY_VIEW
import org.fossify.calendar.helpers.REMINDER_OFF
import org.fossify.calendar.helpers.WEEKLY_VIEW
import org.fossify.calendar.helpers.YEARLY_VIEW
import org.fossify.calendar.models.CalendarEntity
import org.fossify.commons.dialogs.ColorPickerDialog
import org.fossify.commons.dialogs.CustomIntervalPickerDialog
import org.fossify.commons.extensions.formatMinutesToTimeString
import org.fossify.commons.extensions.getFormattedMinutes
import org.fossify.commons.extensions.showPickSecondsDialogHelper
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.FONT_SIZE_EXTRA_LARGE
import org.fossify.commons.helpers.FONT_SIZE_LARGE
import org.fossify.commons.helpers.FONT_SIZE_MEDIUM
import org.fossify.commons.helpers.FONT_SIZE_SMALL
import org.fossify.commons.helpers.IS_CUSTOMIZING_COLORS
import org.fossify.commons.helpers.PERMISSION_READ_CALENDAR
import org.fossify.commons.helpers.PERMISSION_WRITE_CALENDAR
import org.fossify.commons.helpers.ensureBackgroundThread
import org.fossify.commons.helpers.isRPlus
import java.io.OutputStream
import java.util.Locale

/**
 * Everything Fossify Calendar had on its own settings screen, as Plenty settings pages (the same look, search and
 * layout as every other Plenty app): new events, views, reminders, phone calendars (CalDAV), widgets, and your data.
 */
class CalendarOptions(private val activity: SimpleActivity, private val redraw: () -> Unit) {
    private val config get() = activity.config
    private fun s(id: Int) = activity.getString(id)
    private fun c(id: Int) = activity.getString(id)

    /** The rows on the main settings page that open these pages. */
    fun mainRows(): List<SettingsRow> = listOf(
        SettingsRow.Page(s(R.string.co_events), org.fossify.commons.R.drawable.plenty_ic_home, EVENTS),
        SettingsRow.Page(s(R.string.co_views), org.fossify.commons.R.drawable.plenty_ic_globe, VIEWS),
        SettingsRow.Page(s(R.string.co_reminders), org.fossify.commons.R.drawable.plenty_ic_bell, REMINDERS),
        SettingsRow.Page(s(R.string.co_widgets), org.fossify.commons.R.drawable.plenty_ic_palette, WIDGETS),
    )

    /** Rows for Sync and your data. */
    fun dataRows(): List<SettingsRow> = listOf(
        SettingsRow.Page(s(R.string.co_caldav), org.fossify.commons.R.drawable.plenty_ic_sync, CALDAV, summary = {
            s(if (config.caldavSync) org.fossify.commons.R.string.plenty_on else org.fossify.commons.R.string.plenty_off)
        }),
        SettingsRow.Page(s(R.string.co_data), org.fossify.commons.R.drawable.plenty_ic_data, DATA),
    )

    fun page(id: String): SettingsPage? = when (id) {
        EVENTS -> events()
        VIEWS -> views()
        REMINDERS -> reminders()
        CALDAV -> caldav()
        WIDGETS -> widgets()
        DATA -> data()
        else -> null
    }

    // ------------------------------------------------------------------ new events and tasks

    private fun startTimeText(): String = when (config.defaultStartTime) {
        DEFAULT_START_TIME_CURRENT_TIME -> c(R.string.current_time)
        DEFAULT_START_TIME_NEXT_FULL_HOUR -> c(R.string.next_full_hour)
        else -> {
            val h = config.defaultStartTime / 60
            val m = config.defaultStartTime % 60
            org.fossify.calendar.helpers.Formatter.getTime(activity, org.joda.time.DateTime.now().withHourOfDay(h).withMinuteOfHour(m))
        }
    }

    private var defaultCalendarName: String? = null

    private fun events(): SettingsPage {
        if (defaultCalendarName == null) ensureBackgroundThread {
            val name = if (config.defaultCalendarId == -1L) c(R.string.last_used_one)
            else activity.calendarsDB.getCalendarWithId(config.defaultCalendarId)?.title ?: c(R.string.last_used_one)
            defaultCalendarName = name
            activity.runOnUiThread { redraw() }
        }
        return SettingsPage(
            EVENTS, s(R.string.co_events), org.fossify.commons.R.drawable.plenty_ic_home, s(R.string.co_events_desc), listOf(
                SettingsSection(
                    s(R.string.co_new_events), listOf(
                        SettingsRow.Action(s(R.string.co_default_calendar), value = { defaultCalendarName ?: "…" }) {
                            SelectCalendarDialog(
                                activity = activity, currCalendar = config.defaultCalendarId, showCalDAVCalendars = true,
                                showNewCalendarOption = false, addLastUsedOneAsFirstOption = true, showOnlyWritable = true, showManageCalendars = false,
                            ) { cal ->
                                config.defaultCalendarId = cal.id!!
                                defaultCalendarName = null
                                redraw()
                            }
                        },
                        SettingsRow.Choice(
                            title = s(R.string.co_default_start),
                            options = { listOf(DEFAULT_START_TIME_CURRENT_TIME to c(R.string.current_time), DEFAULT_START_TIME_NEXT_FULL_HOUR to c(R.string.next_full_hour)) +
                                (if (config.defaultStartTime >= 0) listOf(config.defaultStartTime to startTimeText()) else emptyList()) },
                            get = { config.defaultStartTime },
                            set = { config.defaultStartTime = it },
                        ),
                        SettingsRow.Action(s(R.string.co_default_duration), value = {
                            if (config.defaultDuration == 0) "0 " + c(org.fossify.commons.R.string.minutes_raw) else activity.getFormattedMinutes(config.defaultDuration, false)
                        }) {
                            CustomIntervalPickerDialog(activity, config.defaultDuration * 60) { v ->
                                config.defaultDuration = v / 60
                                redraw()
                            }
                        },
                        SettingsRow.Toggle(s(R.string.co_time_zones), s(R.string.co_time_zones_info), { config.allowChangingTimeZones }, { config.allowChangingTimeZones = it }),
                        SettingsRow.Toggle(s(R.string.co_tasks), s(R.string.co_tasks_info), { config.allowCreatingTasks }, { config.allowCreatingTasks = it }),
                    )
                ),
                SettingsSection(
                    s(R.string.co_lists), listOf(
                        SettingsRow.Action(s(R.string.co_past_events), value = {
                            if (config.displayPastEvents == 0) c(org.fossify.commons.R.string.never) else activity.getFormattedMinutes(config.displayPastEvents, false)
                        }) {
                            CustomIntervalPickerDialog(activity, config.displayPastEvents * 60) { v ->
                                config.displayPastEvents = v / 60
                                redraw()
                            }
                        },
                        SettingsRow.Toggle(s(R.string.co_dim_past), null, { config.dimPastEvents }, { config.dimPastEvents = it }),
                        SettingsRow.Toggle(s(R.string.co_dim_tasks), null, { config.dimCompletedTasks }, { config.dimCompletedTasks = it }),
                        SettingsRow.Toggle(s(R.string.co_show_description), null, { config.displayDescription }, { config.displayDescription = it }),
                        SettingsRow.Toggle(s(R.string.co_replace_description), s(R.string.co_replace_description_info), { config.replaceDescription }, { config.replaceDescription = it },
                            visible = { config.displayDescription }),
                    )
                ),
            )
        )
    }

    // ------------------------------------------------------------------ views

    private fun hours(h: Int) = if (config.use24HourFormat) String.format(Locale.getDefault(), "%02d:00", h)
    else java.text.SimpleDateFormat("h a", Locale.getDefault()).format(java.util.Calendar.getInstance().apply { set(java.util.Calendar.HOUR_OF_DAY, h); set(java.util.Calendar.MINUTE, 0) }.time)

    private fun views() = SettingsPage(
        VIEWS, s(R.string.co_views), org.fossify.commons.R.drawable.plenty_ic_globe, s(R.string.co_views_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.co_calendars_shown), s(R.string.co_calendars_shown_info)) {
                        activity.startActivity(Intent(activity, ManageCalendarsActivity::class.java))
                    },
                    SettingsRow.Action(s(R.string.co_quick_filter), s(R.string.co_quick_filter_info)) {
                        SelectCalendarsDialog(activity, config.quickFilterCalendars) { config.quickFilterCalendars = it }
                    },
                    SettingsRow.Choice(
                        title = s(R.string.co_font_size),
                        options = { listOf(FONT_SIZE_SMALL to c(org.fossify.commons.R.string.small), FONT_SIZE_MEDIUM to c(org.fossify.commons.R.string.medium),
                            FONT_SIZE_LARGE to c(org.fossify.commons.R.string.large), FONT_SIZE_EXTRA_LARGE to c(org.fossify.commons.R.string.extra_large)) },
                        get = { config.fontSize },
                        set = { config.fontSize = it; activity.updateWidgets() },
                    ),
                    SettingsRow.Toggle(s(R.string.co_highlight_weekends), null, { config.highlightWeekends }, { config.highlightWeekends = it }),
                    SettingsRow.Colour(
                        title = s(R.string.co_weekend_colour),
                        palette = listOf(0xFFE53935.toInt(), 0xFFFB8C00.toInt(), 0xFF43A047.toInt(), 0xFF1E88E5.toInt(), 0xFF8E24AA.toInt(), 0xFF757575.toInt()),
                        get = { config.highlightWeekendsColor },
                        set = { config.highlightWeekendsColor = it },
                        visible = { config.highlightWeekends },
                    ),
                )
            ),
            SettingsSection(
                s(R.string.co_week_view), listOf(
                    SettingsRow.Choice(
                        title = s(R.string.co_start_day_at),
                        options = { (0..16).map { it to hours(it) } },
                        get = { config.startWeeklyAt },
                        set = { config.startWeeklyAt = it },
                    ),
                    SettingsRow.Toggle(s(R.string.co_start_with_today), null, { config.startWeekWithCurrentDay }, { config.startWeekWithCurrentDay = it }),
                    SettingsRow.Toggle(s(R.string.co_day_count), s(R.string.co_day_count_info), { config.allowCustomizeDayCount }, { config.allowCustomizeDayCount = it }),
                    SettingsRow.Toggle(s(R.string.co_midnight), s(R.string.co_midnight_info), { config.showMidnightSpanningEventsAtTop }, { config.showMidnightSpanningEventsAtTop = it }),
                )
            ),
            SettingsSection(
                s(R.string.co_month_view), listOf(
                    SettingsRow.Toggle(s(R.string.co_week_numbers), null, { config.showWeekNumbers }, { config.showWeekNumbers = it }),
                    SettingsRow.Toggle(s(R.string.co_grid), null, { config.showGrid }, { config.showGrid = it; activity.updateWidgets() }),
                )
            ),
        )
    )

    // ------------------------------------------------------------------ reminders

    private fun reminderRow(title: Int, get: () -> Int, set: (Int) -> Unit) = SettingsRow.Action(
        s(title), value = { val v = get(); if (v == REMINDER_OFF) c(org.fossify.commons.R.string.plenty_off) else activity.getFormattedMinutes(v) },
        visible = { !config.usePreviousEventReminders },
    ) {
        activity.showPickSecondsDialogHelper(get()) { v ->
            set(if (v == -1 || v == 0) v else v / 60)
            redraw()
        }
    }

    private fun reminders() = SettingsPage(
        REMINDERS, s(R.string.co_reminders), org.fossify.commons.R.drawable.plenty_ic_bell, s(R.string.co_reminders_desc), listOf(
            SettingsSection(
                s(R.string.co_new_events), listOf(
                    SettingsRow.Toggle(s(R.string.co_last_reminders), s(R.string.co_last_reminders_info), { config.usePreviousEventReminders }, { config.usePreviousEventReminders = it }),
                    reminderRow(R.string.co_reminder_1, { config.defaultReminder1 }) { config.defaultReminder1 = it },
                    reminderRow(R.string.co_reminder_2, { config.defaultReminder2 }) { config.defaultReminder2 = it },
                    reminderRow(R.string.co_reminder_3, { config.defaultReminder3 }) { config.defaultReminder3 = it },
                )
            ),
            SettingsSection(
                s(R.string.co_when_it_goes_off), listOf(
                    SettingsRow.Action(s(R.string.co_notifications), s(R.string.co_notifications_info)) {
                        try {
                            activity.startActivity(Intent(android.provider.Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(android.provider.Settings.EXTRA_APP_PACKAGE, activity.packageName))
                        } catch (_: Exception) {
                        }
                    },
                    SettingsRow.Choice(
                        title = s(R.string.co_sound_as),
                        info = s(R.string.co_sound_as_info),
                        options = { listOf(AudioManager.STREAM_ALARM to c(R.string.alarm_stream), AudioManager.STREAM_SYSTEM to c(R.string.system_stream),
                            AudioManager.STREAM_NOTIFICATION to c(R.string.notification_stream), AudioManager.STREAM_RING to c(R.string.ring_stream)) },
                        get = { config.reminderAudioStream },
                        set = { config.reminderAudioStream = it },
                    ),
                    SettingsRow.Toggle(s(R.string.co_vibrate), null, { config.vibrateOnReminder }, { config.vibrateOnReminder = it }),
                    SettingsRow.Toggle(s(R.string.co_loop), s(R.string.co_loop_info), { config.loopReminders }, { config.loopReminders = it }),
                    SettingsRow.Toggle(s(R.string.co_same_snooze), s(R.string.co_same_snooze_info), { config.useSameSnooze }, { config.useSameSnooze = it }),
                    SettingsRow.Action(s(R.string.co_snooze), value = { activity.formatMinutesToTimeString(config.snoozeTime) }, visible = { config.useSameSnooze }) {
                        activity.showPickSecondsDialogHelper(config.snoozeTime, true) { v ->
                            config.snoozeTime = v / 60
                            redraw()
                        }
                    },
                )
            ),
        )
    )

    // ------------------------------------------------------------------ phone calendars (CalDAV)

    private fun caldav() = SettingsPage(
        CALDAV, s(R.string.co_caldav), org.fossify.commons.R.drawable.plenty_ic_sync, s(R.string.co_caldav_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Toggle(s(R.string.co_caldav_on), s(R.string.co_caldav_on_info), { config.caldavSync }, { on ->
                        if (on) {
                            activity.handlePermission(PERMISSION_WRITE_CALENDAR) { w ->
                                if (w) activity.handlePermission(PERMISSION_READ_CALENDAR) { r ->
                                    if (r) activity.handleNotificationPermission { granted -> if (granted) pickSynced() }
                                }
                            }
                        } else {
                            stopCaldav()
                        }
                    }),
                    SettingsRow.Action(s(R.string.co_caldav_pick), visible = { config.caldavSync }) { pickSynced() },
                    SettingsRow.Toggle(s(R.string.co_pull_refresh), null, { config.pullToRefresh }, { config.pullToRefresh = it }, visible = { config.caldavSync }),
                )
            ),
        )
    )

    private fun stopCaldav() {
        config.caldavSync = false
        ensureBackgroundThread {
            config.getSyncedCalendarIdsAsList().forEach { activity.calDAVHelper.deleteCalDAVCalendarEvents(it.toLong()) }
            activity.calendarsDB.deleteCalendarsWithCalendarIds(config.getSyncedCalendarIdsAsList())
            activity.runOnUiThread { redraw() }
        }
    }

    /** Which phone calendars to show, then adds new ones and drops ones no longer picked (Fossify's own steps). */
    private fun pickSynced() {
        val oldIds = config.getSyncedCalendarIdsAsList()
        ManageSyncedCalendarsDialog(activity) {
            val newIds = config.getSyncedCalendarIdsAsList()
            if (newIds.isEmpty() && !config.caldavSync) return@ManageSyncedCalendarsDialog
            config.caldavSync = newIds.isNotEmpty()
            if (config.caldavSync) activity.toast(R.string.syncing)
            redraw()
            ensureBackgroundThread {
                if (newIds.isNotEmpty()) {
                    val existing = activity.eventsHelper.getCalendarsSync().map { it.getDisplayTitle().lowercase(Locale.getDefault()) }.toMutableList()
                    activity.getSyncedCalDAVCalendars().forEach {
                        val title = it.getFullTitle()
                        if (!existing.contains(title.lowercase(Locale.getDefault()))) {
                            val cal = CalendarEntity(id = null, title = it.displayName, color = it.color, caldavCalendarId = it.id, caldavDisplayName = it.displayName, caldavEmail = it.accountName)
                            existing.add(title.lowercase(Locale.getDefault()))
                            activity.eventsHelper.insertOrUpdateCalendar(activity, cal)
                        }
                    }
                    with(activity) {
                        syncCalDAVCalendars {
                            calDAVHelper.refreshCalendars(showToasts = true, scheduleNextSync = true) {
                                if (config.caldavSync) toast(R.string.synchronization_completed)
                            }
                        }
                    }
                }
                val removed = oldIds.filter { !newIds.contains(it) }
                removed.forEach {
                    activity.calDAVHelper.deleteCalDAVCalendarEvents(it.toLong())
                    activity.eventsHelper.getCalendarWithCalDAVCalendarId(it)?.apply { activity.eventsHelper.deleteCalendars(arrayListOf(this), true) }
                }
                activity.calendarsDB.deleteCalendarsWithCalendarIds(removed)
            }
        }
    }

    // ------------------------------------------------------------------ widgets

    private fun widgets() = SettingsPage(
        WIDGETS, s(R.string.co_widgets), org.fossify.commons.R.drawable.plenty_ic_palette, s(R.string.co_widgets_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.co_widget_colours), s(R.string.co_widget_colours_info)) {
                        activity.startActivity(Intent(activity, WidgetListConfigureActivity::class.java).putExtra(IS_CUSTOMIZING_COLORS, true))
                    },
                    SettingsRow.Choice(
                        title = s(R.string.co_widget_opens),
                        options = { listOf(DAILY_VIEW to c(R.string.daily_view), WEEKLY_VIEW to c(R.string.weekly_view), MONTHLY_VIEW to c(R.string.monthly_view),
                            MONTHLY_DAILY_VIEW to c(R.string.monthly_daily_view), YEARLY_VIEW to c(R.string.yearly_view), EVENTS_LIST_VIEW to c(R.string.simple_event_list),
                            LAST_VIEW to c(R.string.last_view)) },
                        get = { config.listWidgetViewToOpen },
                        set = { config.listWidgetViewToOpen = it; activity.updateWidgets() },
                    ),
                )
            ),
        )
    )

    // ------------------------------------------------------------------ your data

    private var exportCalendars: List<Long> = emptyList()

    private fun data() = SettingsPage(
        DATA, s(R.string.co_data), org.fossify.commons.R.drawable.plenty_ic_data, s(R.string.co_data_desc), listOf(
            SettingsSection(
                s(R.string.co_ics), listOf(
                    SettingsRow.Action(s(R.string.co_export), s(R.string.co_export_info)) { exportEvents() },
                    SettingsRow.Action(s(R.string.co_import), s(R.string.co_import_info)) { importEvents.invoke() },
                )
            ),
            SettingsSection(
                s(R.string.co_auto_backups), listOf(
                    SettingsRow.Toggle(s(R.string.co_auto_backups_on), s(R.string.co_auto_backups_info), { config.autoBackup }, { on ->
                        if (on) {
                            ManageAutomaticBackupsDialog(activity = activity, onSuccess = {
                                config.autoBackup = true
                                activity.scheduleNextAutomaticBackup()
                                redraw()
                            })
                        } else {
                            activity.cancelScheduledAutomaticBackup()
                            config.autoBackup = false
                        }
                    }, visible = { isRPlus() }),
                    SettingsRow.Action(s(R.string.co_auto_backups_manage), visible = { isRPlus() && config.autoBackup }) {
                        ManageAutomaticBackupsDialog(activity = activity, onSuccess = { activity.scheduleNextAutomaticBackup() })
                    },
                )
            ),
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.co_delete_all), s(R.string.co_delete_all_info), danger = true) { a ->
                        family.plenty.ui.PlentyDialogs.show(a, s(R.string.co_delete_all), s(R.string.co_delete_all_sure), s(R.string.co_delete_all), {
                            ensureBackgroundThread {
                                val ids = activity.eventsDB.getEventIds()
                                CalendarBin.keepAll(activity, ids)
                                activity.eventsHelper.deleteAllEvents()
                                activity.runOnUiThread { family.plenty.bin.PlentyBin.tellIfPending(activity) }
                            }
                        }, s(org.fossify.commons.R.string.cancel))
                    },
                )
            ),
        )
    )

    /** Picks which calendars, asks about a password, then where to save (the activity picks the file). */
    private fun exportEvents() {
        ExportEventsDialog(activity = activity, path = config.lastExportPath, hidePath = true) { file, calendars ->
            exportCalendars = calendars
            PlentyProtect.askPassword(activity) { pw ->
                exportPassword = pw
                pickExport(if (pw != null) file.name + PlentyProtect.SUFFIX else file.name)
            }
        }
    }

    private var exportPassword: CharArray? = null

    /** Set by the settings screen: opens the file picker to save (CreateDocument) and to open (OpenDocument). */
    var pickExport: (String) -> Unit = {}
    var importEvents: () -> Unit = {}

    /** Called with the file picked to save to. */
    fun exportTo(uri: android.net.Uri) {
        PlentyProtect.expect(uri, exportPassword)
        exportPassword = null
        val out: OutputStream = try {
            PlentyProtect.openOutput(activity, uri)
        } catch (_: Exception) {
            activity.toast(org.fossify.commons.R.string.exporting_failed)
            return
        }
        ensureBackgroundThread {
            val events = activity.eventsHelper.getEventsToExport(calendars = exportCalendars, exportEvents = config.exportEvents, exportTasks = config.exportTasks, exportPastEntries = config.exportPastEntries)
            if (events.isEmpty()) {
                out.close()
                activity.toast(org.fossify.commons.R.string.no_entries_for_exporting)
                return@ensureBackgroundThread
            }
            IcsExporter(activity).exportEvents(out, events, true) { result ->
                try {
                    out.close()
                } catch (_: Exception) {
                }
                activity.toast(when (result) {
                    IcsExporter.ExportResult.EXPORT_OK -> org.fossify.commons.R.string.exporting_successful
                    IcsExporter.ExportResult.EXPORT_PARTIAL -> org.fossify.commons.R.string.exporting_some_entries_failed
                    else -> org.fossify.commons.R.string.exporting_failed
                })
            }
        }
    }

    /** Called with the file picked to bring in: asks for its password first if it has one. */
    fun importFrom(uri: android.net.Uri) {
        PlentyProtect.prepareImport(activity, uri) { activity.tryImportEventsFromFile(uri) }
    }

    companion object {
        const val EVENTS = "co_events"
        const val VIEWS = "co_views"
        const val REMINDERS = "co_reminders"
        const val CALDAV = "co_caldav"
        const val WIDGETS = "co_widgets"
        const val DATA = "co_data"
    }
}

