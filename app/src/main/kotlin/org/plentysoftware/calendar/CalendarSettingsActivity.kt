package org.plentysoftware.calendar

import org.fossify.calendar.extensions.config
import org.fossify.calendar.extensions.eventsHelper
import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.text.InputType
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.LinearLayout
import org.plentysoftware.connect.Connect
import org.plentysoftware.settings.ColourDialog
import org.plentysoftware.settings.ConnectPage
import org.plentysoftware.settings.PlentySettingsScreen
import org.plentysoftware.settings.SettingsPage
import org.plentysoftware.settings.SettingsRow
import org.plentysoftware.settings.SettingsSection
import org.plentysoftware.settings.SharedPages
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyAlertBuilder
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.choose
import org.fossify.calendar.R
import org.fossify.calendar.activities.SimpleActivity
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.toast

/**
 * Plenty Calendar's settings, in the order every Plenty app has (SharedPages.main, 0.20.0): Plenty Connect (and Other
 * ways to sync), Your data, Backups and the Recycle bin, then Calendar's own (Calendars, Phone accounts, New events,
 * Views), Notifications (reminders), Permissions, Look and feel (widgets under Make it yours), Privacy and security,
 * and Help and About.
 */
class CalendarSettingsActivity : SimpleActivity() {
    private lateinit var screen: PlentySettingsScreen
    private val options by lazy { CalendarOptions(this) { if (!isDestroyed) screen.draw() } }

    private val saveIcs = registerForActivityResult(androidx.activity.result.contract.ActivityResultContracts.CreateDocument("text/calendar")) { uri ->
        if (uri != null) options.exportTo(uri)
    }
    // one calendar file, or many at once: each becomes its own calendar (see CalendarImport)
    private val openIcs = registerForActivityResult(androidx.activity.result.contract.ActivityResultContracts.OpenMultipleDocuments()) { uris ->
        if (uris.isNotEmpty()) CalendarImport(this) { }.start(uris)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // only the app itself may ask for something to be done as Settings opens: Android's "app settings" link and
        // other apps come in through the alias and always land on the first page (the screen drops their extras too)
        val inside = PlentySettingsScreen.isFromInside(this)
        screen = PlentySettingsScreen(this, ::page) { row ->
            if (SharedPages.changesLook(row, this)) recreate()
        }
        screen.onCreate()
        options.pickExport = { name ->
            try {
                saveIcs.launch(name)
            } catch (_: Exception) {
                toast(org.fossify.commons.R.string.system_service_disabled)
            }
        }
        options.importEvents = {
            try {
                openIcs.launch(arrayOf("text/calendar", "application/octet-stream", "*/*"))
            } catch (_: Exception) {
                toast(org.fossify.commons.R.string.system_service_disabled)
            }
        }
        // from the + on the main screen: straight to adding a linked calendar, or bringing in files
        if (savedInstanceState == null && inside) when (intent.getStringExtra(EXTRA_DO)) {
            DO_ADD_LINK -> addLink()
            DO_IMPORT -> options.importEvents()
        }
    }

    override fun onResume() {
        super.onResume()
        screen.onResume()
        refreshCalendars()
    }

    /** The calendar list comes from the database, which can't be read on the main thread. */
    private fun refreshCalendars() {
        org.fossify.commons.helpers.ensureBackgroundThread {
            val list = try {
                eventsHelper.getCalendarsSync()
            } catch (_: Exception) {
                emptyList()
            }
            val f = CalendarStatus.Facts(this)
            runOnUiThread {
                calendars = list
                facts = f
                if (!isDestroyed) screen.draw()
            }
        }
    }

    private var calendars: List<org.fossify.calendar.models.CalendarEntity> = emptyList()

    private fun s(id: Int) = getString(id)

    private fun page(id: String): SettingsPage? = when {
        id == PlentySettingsScreen.MAIN -> main()
        id == CALENDARS || id == HOUSEHOLD || id == LINKS -> calendarsPage()
        id.startsWith(LINK) -> CalendarLinks.all(this).firstOrNull { it.id == id.removePrefix(LINK) }?.let { link(it) }
        id.startsWith(SERVER_LINK) -> id.removePrefix(SERVER_LINK).toLongOrNull()?.let { serverLink(it) }
        id == ACCOUNTS -> accounts()
        id == ConnectPage.ID -> ConnectPage.page(
            activity = this,
            kinds = listOf(CalendarSync.EVENTS to s(R.string.cs_sync_events)),
            syncNow = {
                toast(org.fossify.commons.R.string.plenty_connect_syncing)
                CalendarSync.maybeSync(this, force = true) { problem ->
                    runOnUiThread {
                        toast(problem ?: s(org.fossify.commons.R.string.plenty_connect_sync_done))
                        if (!isDestroyed) screen.draw()
                    }
                }
            },
            redraw = { screen.draw() },
        )
        options.page(id) != null -> options.page(id)
        else -> SharedPages.shared(this, id) { screen.draw() }
    }

    private fun main(): SettingsPage {
        SharedPages.issuesUrl = "$REPO/issues"
        SharedPages.usesHomeAssistant = true
        return SharedPages.main(
            context = this,
            icon = R.drawable.cal_ic_calendar,
            description = s(R.string.cs_settings_desc),
            appSections = listOf(
                SettingsSection(
                    s(R.string.csl_calendar), listOf(
                        SettingsRow.Page(s(R.string.cs_calendars), R.drawable.cal_ic_calendar, CALENDARS),
                        // calendars from the phone's own accounts (DAVx⁵, Google…): Calendar's own, not Plenty Connect's
                        SettingsRow.Page(s(R.string.cs_phone_accounts), org.fossify.commons.R.drawable.plenty_ic_person, ACCOUNTS),
                    ) + options.mainRows(),
                ),
            ),
            // reminders are Calendar's notifications: one Notifications page, Android's settings last
            notificationsPage = CalendarOptions.NOTIFICATIONS,
            backupsPage = CalendarOptions.BACKUPS,
            dataPage = CalendarOptions.DATA,
            helpUrl = "$REPO#help",
            about = SharedPages.AboutInfo(
                credits = listOf(
                    s(R.string.cs_credit_icsx5) to "https://icsx5.bitfire.at",
                    s(R.string.cs_credit_davx5) to "https://www.davx5.com",
                ),
            ),
        )
    }

    // ------------------------------------------------------------------ Calendars (0.11: one page for all of them)

    /** Facts about the calendars for this page, read off the main thread with the list (see [refreshCalendars]). */
    private var facts: CalendarStatus.Facts? = null

    private fun calendarRow(c: org.fossify.calendar.models.CalendarEntity, f: CalendarStatus.Facts) =
        SettingsRow.Custom(c.getDisplayTitle()) { a ->
            // a tap: edit it, its link's page, or delete it (always the last, in red)
            CalendarRows.manageRow(a, c.getDisplayTitle(), c.color, CalendarStatus.of(this, f, c)) { CalendarActions.menu(a, c, f) { refreshCalendars() } }
        }

    private fun calendarsPage(): SettingsPage {
        val f = facts ?: CalendarStatus.Facts(this)
        val joined = Connect.client(this).isJoined
        val byGroup = CalendarStatus.sorted(f, calendars).groupBy { CalendarStatus.group(f, it) }
        fun rowsOf(g: CalendarStatus.Group) = byGroup[g].orEmpty().map { calendarRow(it, f) }
        val links = CalendarLinks.all(this)
        return SettingsPage(
            CALENDARS, s(R.string.cs_calendars), R.drawable.cal_ic_calendar, s(R.string.cs_calendars_page_desc), listOfNotNull(
                SettingsSection(
                    null, listOf(
                        SettingsRow.Action(s(R.string.cs_new_calendar), icon = R.drawable.cal_ic_calendar_new) { a ->
                            org.fossify.calendar.dialogs.EditCalendarDialog(a) { refreshCalendars() }
                        },
                        SettingsRow.Action(s(R.string.ca_delete_title), icon = R.drawable.cal_ic_delete, visible = { calendars.isNotEmpty() }) { a ->
                            CalendarActions.pickToDelete(a, calendars, facts ?: CalendarStatus.Facts(a)) { refreshCalendars() }
                        },
                    )
                ),
                SettingsSection(
                    s(R.string.cs_group_account), rowsOf(CalendarStatus.Group.ACCOUNT) + listOf(
                        SettingsRow.Page(s(R.string.cs_phone_accounts), org.fossify.commons.R.drawable.plenty_ic_person, ACCOUNTS),
                    )
                ),
                SettingsSection(
                    s(R.string.cs_group_shared), rowsOf(CalendarStatus.Group.SHARED) + listOfNotNull(
                        SettingsRow.Note(s(R.string.cs_none_shared)).takeIf { byGroup[CalendarStatus.Group.SHARED].isNullOrEmpty() && joined },
                        SettingsRow.Action(s(R.string.cs_how_sharing), icon = R.drawable.cal_ic_share) { a ->
                            PlentyDialogs.show(a, s(R.string.cs_how_sharing), s(R.string.cs_how_sharing_text), s(org.fossify.commons.R.string.ok), {})
                        },
                        SettingsRow.Note(s(R.string.ch_not_joined)).takeIf { !joined },
                        SettingsRow.Page(s(org.fossify.commons.R.string.plenty_connect), org.fossify.commons.R.drawable.plenty_ic_sync, ConnectPage.ID).takeIf { !joined },
                    )
                ),
                SettingsSection(
                    s(R.string.cs_group_linked), rowsOf(CalendarStatus.Group.LINKED) + listOfNotNull(
                        SettingsRow.Action(s(R.string.cl_add), icon = R.drawable.cal_ic_link) { addLink() },
                        SettingsRow.Action(s(R.string.cl_refresh_all), icon = R.drawable.cal_ic_refresh) { refresh(null) }.takeIf { links.isNotEmpty() },
                        SettingsRow.Note(s(R.string.cl_note)),
                    )
                ),
                SettingsSection(s(R.string.cs_group_ha), haRows()).takeIf { it.rows.isNotEmpty() },
                SettingsSection(
                    s(R.string.cs_group_local), rowsOf(CalendarStatus.Group.LOCAL) + listOf(
                        SettingsRow.Note(s(if (joined) R.string.cs_local_note else R.string.cs_local_note_not_joined)),
                    )
                ),
                SettingsSection(
                    s(R.string.ac_section), listOf(
                        SettingsRow.Toggle(s(R.string.ac_toggle), s(R.string.ac_toggle_info), { AndroidCalendars.isOn(this) }, { on -> setOtherApps(on) }),
                    )
                ),
            )
        )
    }

    /** "Show in other apps": asks for the calendar permission first, then writes every calendar to Android's store. */
    private fun setOtherApps(on: Boolean) {
        if (!on) {
            AndroidCalendars.turnOff(this)
            screen.draw()
            return
        }
        handlePermission(org.fossify.commons.helpers.PERMISSION_WRITE_CALENDAR) { w ->
            if (w) handlePermission(org.fossify.commons.helpers.PERMISSION_READ_CALENDAR) { r ->
                if (r) {
                    AndroidCalendars.turnOn(this)
                    toast(R.string.ac_turned_on)
                } else toast(R.string.ac_needs_permission)
                screen.draw()
            } else {
                toast(R.string.ac_needs_permission)
                screen.draw()
            }
        }
    }

    /** Home Assistant's calendars shown here, and whether each can be changed from this phone. */
    private fun haRows(): List<SettingsRow> = HouseholdCalendars.haCaps(this).mapNotNull { (id, caps) ->
        val title = calendars.firstOrNull { it.id == id }?.title?.removeSuffix(" · Home Assistant") ?: return@mapNotNull null
        SettingsRow.Action(
            title = title,
            info = s(R.string.ch_ha_info),
            value = { s(if (caps.any) R.string.ch_ha_two_way else R.string.ch_ha_view_only) },
            onClick = { a -> PlentyDialogs.show(a, title, s(if (caps.any) R.string.ch_ha_info else R.string.ch_ha_read_only), s(org.fossify.commons.R.string.ok), {}) },
        )
    }

    // ------------------------------------------------------------------ calendar links on this phone

    private fun status(link: CalendarLinks.Link): String = when {
        link.problem != null -> getString(R.string.cl_problem, link.problem)
        link.fetched == 0L -> s(R.string.cl_not_yet)
        else -> getString(R.string.cl_status, link.events, PlentyUi.ago(this@CalendarSettingsActivity, link.fetched))
    }

    private val refreshChoices
        get() = listOf(1 to s(R.string.cl_hourly), 24 to s(R.string.cl_daily), 168 to s(R.string.cl_weekly))

    /** The server can take this phone's links ("Share with family"): joined, and the server says it can (0.20.0). */
    private fun serverTakesLinks() = Connect.client(this).isJoined && HouseholdCalendars.has(this, HouseholdCalendars.LINKS)

    private fun link(link: CalendarLinks.Link) = SettingsPage(
        LINK + link.id, link.name, R.drawable.cal_ic_link, CalendarLinks.shown(link.url), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.cl_last), value = { CalendarLinks.all(this).firstOrNull { it.id == link.id }?.let { status(it) } }) {},
                    SettingsRow.Action(s(R.string.cl_refresh_now)) { refresh(link) },
                    SettingsRow.Choice(
                        title = s(R.string.cl_every),
                        info = s(R.string.cl_every_info),
                        options = { refreshChoices },
                        get = { CalendarLinks.all(this).firstOrNull { it.id == link.id }?.every ?: 24 },
                        set = { CalendarLinks.setEvery(this, link, it) },
                    ),
                    SettingsRow.Action(s(R.string.cl_share_family), s(R.string.cl_share_family_info), visible = { serverTakesLinks() }) { a ->
                        PlentyDialogs.show(a, s(R.string.cl_share_family), getString(R.string.cl_share_family_sure, link.name), s(R.string.cl_share_family), {
                            toast(R.string.cl_refreshing)
                            org.fossify.commons.helpers.ensureBackgroundThread {
                                val current = CalendarLinks.all(this).firstOrNull { it.id == link.id } ?: link
                                val problem = CalendarLinks.moveToServer(this, current)
                                runOnUiThread {
                                    if (problem != null) toast(problem) else {
                                        toast(R.string.cl_added_server)
                                        if (!isDestroyed) finish()
                                    }
                                }
                            }
                        }, s(org.fossify.commons.R.string.cancel))
                    },
                    SettingsRow.Action(s(R.string.cl_remove), danger = true) {
                        PlentyDialogs.show(this, s(R.string.cl_remove), getString(R.string.cl_remove_confirm, link.name), s(R.string.cl_remove), {
                            CalendarLinks.remove(this, link) { runOnUiThread { finish() } }
                        }, s(org.fossify.commons.R.string.cancel))
                    },
                )
            ),
        )
    )

    private fun refresh(link: CalendarLinks.Link?) {
        toast(R.string.cl_refreshing)
        val done = {
            runOnUiThread {
                toast(R.string.cl_refreshed)
                if (!isDestroyed) screen.draw()
            }
        }
        if (link == null) {
            CalendarLinks.refreshDue(this, force = true) { done() }
        } else {
            org.fossify.commons.helpers.ensureBackgroundThread {
                val problem = CalendarLinks.refreshSync(this, link)
                runOnUiThread {
                    toast(problem ?: s(R.string.cl_refreshed))
                    if (!isDestroyed) screen.draw()
                }
            }
        }
    }

    // ------------------------------------------------------------------ calendar links on the server (0.20.0)

    private val serverRefreshChoices
        get() = listOf("hourly" to s(R.string.cl_hourly), "daily" to s(R.string.cl_daily), "weekly" to s(R.string.cl_weekly))

    /** A link on the server you can change (yours, or the household's for an admin): how often, who sees it, remove. */
    private fun serverLink(localId: Long): SettingsPage? {
        val cap = HouseholdCalendars.houseCaps(this)[localId]?.takeIf { HouseholdCalendars.ownsServerLink(this, it) } ?: return null
        val title = calendars.firstOrNull { it.id == localId }?.getDisplayTitle() ?: s(R.string.cs_group_linked)
        fun patch(body: kotlinx.serialization.json.JsonObject) {
            org.fossify.commons.helpers.ensureBackgroundThread {
                val problem = try {
                    Connect.client(this).call("PATCH", "/api/v1/links/${cap.record}", body)
                    null
                } catch (e: Exception) {
                    ServerWords.of(this, e)
                }
                runOnUiThread {
                    toast(problem ?: s(R.string.cl_changed_server))
                    if (problem == null) CalendarSync.maybeSync(this, force = true) { runOnUiThread { if (!isDestroyed) screen.draw() } }
                }
            }
        }
        return SettingsPage(
            SERVER_LINK + localId, title, R.drawable.cal_ic_link, s(R.string.cl_server_page_desc), listOf(
                SettingsSection(
                    null, listOf(
                        SettingsRow.Action(s(R.string.cl_refresh_now)) {
                            toast(R.string.cl_refreshing)
                            org.fossify.commons.helpers.ensureBackgroundThread {
                                val problem = try {
                                    val r = Connect.client(this).call("POST", "/api/v1/links/refresh", kotlinx.serialization.json.buildJsonObject {
                                        put("calendar", kotlinx.serialization.json.JsonPrimitive(cap.record))
                                    }) as? kotlinx.serialization.json.JsonObject
                                    (r?.get("error") as? kotlinx.serialization.json.JsonPrimitive)?.content
                                } catch (e: Exception) {
                                    ServerWords.of(this, e)
                                }
                                CalendarSync.maybeSync(this, force = true)
                                runOnUiThread { toast(problem ?: s(R.string.cl_refreshed)) }
                            }
                        },
                        SettingsRow.Choice(
                            title = s(R.string.cl_every),
                            info = s(R.string.cl_every_info),
                            options = { serverRefreshChoices },
                            get = { HouseholdCalendars.houseCaps(this)[localId]?.refresh?.ifEmpty { "daily" } ?: "daily" },
                            set = { v -> patch(kotlinx.serialization.json.buildJsonObject { put("refresh", kotlinx.serialization.json.JsonPrimitive(v)) }) },
                        ),
                        SettingsRow.Choice(
                            title = s(R.string.cl_who_sees),
                            info = s(R.string.cl_who_sees_info),
                            options = { listOf("household:view" to s(R.string.cl_everyone), "private" to s(R.string.cl_just_me)) },
                            get = { if (HouseholdCalendars.houseCaps(this)[localId]?.share?.startsWith("household") == true) "household:view" else "private" },
                            set = { v -> patch(kotlinx.serialization.json.buildJsonObject { put("share", kotlinx.serialization.json.JsonPrimitive(v)) }) },
                            visible = { cap.owner != "household" },
                        ),
                        SettingsRow.Action(s(R.string.cl_remove), s(R.string.cl_remove_server_info), danger = true) { a ->
                            calendars.firstOrNull { it.id == localId }?.let { c -> CalendarDelete.ask(a, c) { finish() } }
                        },
                    )
                ),
            )
        )
    }

    /** Asks for the link and a name, then where it's kept, then (on this phone) its colour, then adds it. */
    private fun addLink() {
        val pad = PlentyUi.dp(this, 20)
        val box = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(pad, 0, pad, 0)
        }
        val url = EditText(this).apply {
            hint = "https://… or webcal://…"
            contentDescription = s(R.string.cl_address)
            setTextColor(getProperTextColor())
            isSingleLine = true
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_URI
            imeOptions = EditorInfo.IME_ACTION_NEXT
            minHeight = PlentyUi.dp(this@CalendarSettingsActivity, 48)
        }
        val name = EditText(this).apply {
            hint = s(R.string.cl_name)
            contentDescription = s(R.string.cl_name)
            setTextColor(getProperTextColor())
            isSingleLine = true
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
            imeOptions = EditorInfo.IME_ACTION_DONE
            minHeight = PlentyUi.dp(this@CalendarSettingsActivity, 48)
        }
        PlentyUi.readableHint(url)
        PlentyUi.readableHint(name)
        box.addView(url)
        box.addView(name)
        PlentyAlertBuilder(this)
            .setTitle(R.string.cl_add)
            .setView(box)
            .setPositiveButton(R.string.cl_next) { _, _ ->
                val address = url.text.toString().trim()
                if (!CalendarLinks.looksLikeLink(address)) {
                    toast(R.string.cl_bad_address)
                    return@setPositiveButton
                }
                val title = name.text.toString().trim().ifEmpty { Uri.parse(CalendarLinks.clean(address)).host ?: s(R.string.cl_links) }
                // on a phone joined to a server that takes links (0.20.0), anyone can add it for the family: the server
                // fetches it and everyone sees it
                if (serverTakesLinks()) {
                    PlentyDialogs.choose(this, s(R.string.cl_add), null, listOf(
                        PlentyChoice(s(R.string.cl_for_household), s(R.string.cl_for_household_info)) { addToServer(title, address) },
                        PlentyChoice(s(R.string.cl_for_phone), s(R.string.cl_for_phone_info)) { addHere(title, address) },
                    ))
                } else addHere(title, address)
            }
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .create()
            .show()
    }

    private fun addToServer(title: String, address: String) {
        toast(R.string.cl_refreshing)
        org.fossify.commons.helpers.ensureBackgroundThread {
            val problem = try {
                val answer = Connect.client(this).call("POST", "/api/v1/links", kotlinx.serialization.json.buildJsonObject {
                    put("url", kotlinx.serialization.json.JsonPrimitive(CalendarLinks.clean(address)))
                    put("name", kotlinx.serialization.json.JsonPrimitive(title))
                    put("refresh", kotlinx.serialization.json.JsonPrimitive("daily"))
                    put("share", kotlinx.serialization.json.JsonPrimitive("household:view"))
                    if (HouseholdCalendars.isAdmin(this@CalendarSettingsActivity)) put("owner", kotlinx.serialization.json.JsonPrimitive("household"))
                }) as? kotlinx.serialization.json.JsonObject
                // added, but its first fetch didn't work: say so (it's tried again on its schedule)
                (answer?.get("error") as? kotlinx.serialization.json.JsonPrimitive)?.content?.let { getString(R.string.cl_added_server_problem, it) }
            } catch (e: Exception) {
                ServerWords.of(this, e)
            }
            runOnUiThread {
                toast(problem ?: s(R.string.cl_added_server))
                org.plentysoftware.connect.ConnectSync.soon(this, 5)
            }
        }
    }

    private fun addHere(title: String, address: String) {
        ColourDialog(this, s(R.string.cl_colour), PlentyTheme.ACCENT_COLORS, PlentyTheme.ACCENT_COLORS[2]) { colour ->
            toast(R.string.cl_refreshing)
            CalendarLinks.add(this, title, address, colour, 24) { problem ->
                runOnUiThread {
                    toast(problem ?: s(R.string.cl_added))
                    if (!isDestroyed) screen.draw()
                }
            }
        }
    }

    // ------------------------------------------------------------------ phone accounts

    private fun accounts(): SettingsPage {
        val davx = try {
            packageManager.getPackageInfo(DAVX, 0)
            true
        } catch (_: Exception) {
            false
        }
        return SettingsPage(
            ACCOUNTS, s(R.string.cs_phone_accounts), org.fossify.commons.R.drawable.plenty_ic_person, s(R.string.cs_phone_accounts_desc), listOf(
                SettingsSection(null, options.caldavRows()),
                SettingsSection(
                    "DAVx⁵", listOf(
                        SettingsRow.Note(s(R.string.cs_davx_note)),
                        if (davx) {
                            SettingsRow.Action(s(R.string.cs_open_davx)) { packageManager.getLaunchIntentForPackage(DAVX)?.let { i -> startActivity(i) } }
                        } else {
                            SettingsRow.Action(s(R.string.cs_get_davx)) { openLink(it, "https://f-droid.org/packages/$DAVX/") }
                        },
                    )
                ),
                SettingsSection(
                    s(R.string.cs_other_accounts), listOf(
                        SettingsRow.Action(s(R.string.cs_add_account)) {
                            try {
                                startActivity(Intent(android.provider.Settings.ACTION_ADD_ACCOUNT))
                            } catch (_: Exception) {
                            }
                        },
                    )
                ),
            )
        )
    }

    private fun openLink(activity: Activity, url: String) {
        try {
            activity.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
        } catch (_: Exception) {
        }
    }

    companion object {
        const val CALENDARS = "calendars"
        /** Old names for the Calendars page (0.10 and before), still opened by links from other screens. */
        const val HOUSEHOLD = "household"
        /** Something to do as the settings open (from the + on the main screen). */
        const val EXTRA_DO = "calendar_do"
        const val DO_ADD_LINK = "add_link"
        const val DO_IMPORT = "import"
        const val LINKS = "links"
        const val LINK = "link:"
        /** A calendar link on the server, by its calendar's id here. */
        const val SERVER_LINK = "serverlink:"
        const val ACCOUNTS = "accounts"
        private const val DAVX = "at.bitfire.davdroid"
        private const val REPO = "https://github.com/plentysoftware/plenty-calendar"
    }
}
