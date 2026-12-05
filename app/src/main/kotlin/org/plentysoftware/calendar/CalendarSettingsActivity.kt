package org.plentysoftware.calendar

import org.fossify.calendar.extensions.eventsHelper
import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.text.format.DateUtils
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
import org.plentysoftware.ui.choose
import org.fossify.calendar.BuildConfig
import org.fossify.calendar.R
import org.fossify.calendar.activities.SimpleActivity
import org.fossify.commons.dialogs.ConfirmationDialog
import org.fossify.commons.extensions.getAlertDialogBuilder
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setupDialogStuff
import org.fossify.commons.extensions.toast

/**
 * Plenty Calendar's settings, the same layout as every Plenty app (0.11 order): Accounts and sync at the top, then
 * Calendar (Calendars, New events and lists, Views, Widgets), then the shared sections (Look and feel,
 * Notifications with Reminders, Backups and moving with Your data, Privacy and security, Help and About).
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
        // opened by another app (through the exported alias): only the first page, never a page or an action it asks for
        if (intent.component?.className == OUTSIDE_ALIAS) {
            intent.removeExtra(PlentySettingsScreen.EXTRA_PAGE)
            intent.removeExtra(EXTRA_DO)
        }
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
        if (savedInstanceState == null) when (intent.getStringExtra(EXTRA_DO)) {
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
        id == ACCOUNTS -> accounts()
        id == ABOUT -> about()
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
        val client = Connect.client(this)
        return SharedPages.main(
            context = this,
            icon = R.drawable.cal_ic_calendar,
            description = s(R.string.cs_settings_desc),
            appSections = listOf(
                // first, where your calendars are kept in step (0.11: at the very top)
                SettingsSection(
                    s(R.string.csl_accounts), listOf(
                        SettingsRow.Page(s(R.string.cs_accounts), org.fossify.commons.R.drawable.plenty_ic_sync, ACCOUNTS, summary = {
                            if (client.isJoined) s(R.string.cs_accounts_connected) else s(org.fossify.commons.R.string.plenty_connect_not_set_up)
                        }),
                    )
                ),
                SettingsSection(
                    s(R.string.csl_calendar), listOf(
                        SettingsRow.Page(s(R.string.cs_calendars), R.drawable.cal_ic_calendar, CALENDARS, summary = {
                            calendars.size.takeIf { it > 0 }?.let { resources.getQuantityString(R.plurals.cs_calendar_count, it, it) }
                        }),
                    ) + options.mainRows(),
                ),
            ),
            notificationRows = options.notificationRows(),
            // Plenty Connect is on Accounts and sync, at the top: not a second time further down
            connect = false,
            dataPage = CalendarOptions.DATA,
            helpUrl = "$REPO#readme",
            aboutPage = ABOUT,
        )
    }

    // ------------------------------------------------------------------ Calendars (0.11: one page for all of them)

    /** Facts about the calendars for this page, read off the main thread with the list (see [refreshCalendars]). */
    private var facts: CalendarStatus.Facts? = null

    private fun calendarRow(c: org.fossify.calendar.models.CalendarEntity, f: CalendarStatus.Facts, onClick: (Activity) -> Unit) =
        SettingsRow.Custom(c.getDisplayTitle()) { a ->
            CalendarRows.manageRow(a, c.getDisplayTitle(), c.color, CalendarStatus.of(this, f, c)) { onClick(a) }
        }

    private fun edit(c: org.fossify.calendar.models.CalendarEntity): (Activity) -> Unit = { a ->
        org.fossify.calendar.dialogs.EditCalendarDialog(a, c.copy()) { refreshCalendars() }
    }

    private fun calendarsPage(): SettingsPage {
        val f = facts ?: CalendarStatus.Facts(this)
        val joined = Connect.client(this).isJoined
        val byGroup = CalendarStatus.sorted(f, calendars).groupBy { CalendarStatus.group(f, it) }
        fun rowsOf(g: CalendarStatus.Group, tap: (org.fossify.calendar.models.CalendarEntity) -> (Activity) -> Unit = { edit(it) }) =
            byGroup[g].orEmpty().map { calendarRow(it, f) { a -> tap(it)(a) } }
        // a link on this phone opens its own page (fetch, how often, remove); the household's are changed on the server
        val linkTap: (org.fossify.calendar.models.CalendarEntity) -> (Activity) -> Unit = { c ->
            val link = CalendarLinks.all(this).firstOrNull { it.calendarId == c.id }
            if (link != null) { a -> PlentySettingsScreen.open(a, CalendarSettingsActivity::class.java, LINK + link.id) }
            else { _ -> toast(R.string.cl_server_change) }
        }
        val links = CalendarLinks.all(this)
        return SettingsPage(
            CALENDARS, s(R.string.cs_calendars), R.drawable.cal_ic_calendar, s(R.string.cs_calendars_page_desc), listOfNotNull(
                SettingsSection(
                    s(R.string.cs_group_account), rowsOf(CalendarStatus.Group.ACCOUNT) + listOf(
                        SettingsRow.Page(s(R.string.cs_phone_accounts), org.fossify.commons.R.drawable.plenty_ic_person, ACCOUNTS),
                    )
                ),
                SettingsSection(
                    s(R.string.cs_group_shared), rowsOf(CalendarStatus.Group.SHARED) + listOfNotNull(
                        SettingsRow.Note(s(R.string.cs_none_shared)).takeIf { byGroup[CalendarStatus.Group.SHARED].isNullOrEmpty() && joined },
                        SettingsRow.Action(s(R.string.cs_how_sharing), icon = R.drawable.cal_ic_share) { a ->
                            org.plentysoftware.ui.PlentyDialogs.show(a, s(R.string.cs_how_sharing), s(R.string.cs_how_sharing_text), s(org.fossify.commons.R.string.ok), {})
                        },
                        SettingsRow.Note(s(R.string.ch_not_joined)).takeIf { !joined },
                        SettingsRow.Page(s(org.fossify.commons.R.string.plenty_connect), org.fossify.commons.R.drawable.plenty_ic_sync, ConnectPage.ID).takeIf { !joined },
                    )
                ),
                SettingsSection(
                    s(R.string.cs_group_linked), rowsOf(CalendarStatus.Group.LINKED, linkTap) + listOfNotNull(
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
                    null, listOf(
                        SettingsRow.Action(s(R.string.cs_new_calendar), icon = R.drawable.cal_ic_calendar_new) { a ->
                            org.fossify.calendar.dialogs.EditCalendarDialog(a) { refreshCalendars() }
                        },
                    )
                ),
            )
        )
    }

    /** Home Assistant's calendars shown here, and whether each can be changed from this phone. */
    private fun haRows(): List<SettingsRow> = HouseholdCalendars.haCaps(this).mapNotNull { (id, caps) ->
        val title = calendars.firstOrNull { it.id == id }?.title?.removeSuffix(" · Home Assistant") ?: return@mapNotNull null
        SettingsRow.Action(
            title = title,
            info = s(R.string.ch_ha_info),
            value = { s(if (caps.any) R.string.ch_ha_two_way else R.string.ch_ha_view_only) },
            onClick = { a -> org.plentysoftware.ui.PlentyDialogs.show(a, title, s(if (caps.any) R.string.ch_ha_info else R.string.ch_ha_read_only), s(org.fossify.commons.R.string.ok), {}) },
        )
    }

    // ------------------------------------------------------------------ calendar links

    private fun status(link: CalendarLinks.Link): String = when {
        link.problem != null -> getString(R.string.cl_problem, link.problem)
        link.fetched == 0L -> s(R.string.cl_not_yet)
        else -> getString(
            R.string.cl_status,
            link.events,
            org.plentysoftware.ui.PlentyUi.ago(this@CalendarSettingsActivity, link.fetched)
        )
    }

    private val refreshChoices
        get() = listOf(1 to s(R.string.cl_hourly), 24 to s(R.string.cl_daily), 168 to s(R.string.cl_weekly))

    private fun link(link: CalendarLinks.Link) = SettingsPage(
        LINK + link.id, link.name, org.fossify.commons.R.drawable.plenty_ic_globe, link.url, listOf(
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
                    SettingsRow.Action(s(R.string.cl_remove), danger = true) {
                        ConfirmationDialog(this, getString(R.string.cl_remove_confirm, link.name), 0, R.string.cl_remove, org.fossify.commons.R.string.cancel) {
                            CalendarLinks.remove(this, link) { runOnUiThread { finish() } }
                        }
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

    /** Asks for the link and a name, then picks its colour, then adds it. */
    private fun addLink() {
        val pad = (20 * resources.displayMetrics.density).toInt()
        val box = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(pad, 0, pad, 0)
        }
        val url = EditText(this).apply {
            hint = "https://… or webcal://…"
            contentDescription = s(R.string.cl_address)
            setTextColor(getProperTextColor())
            isSingleLine = true
        }
        val name = EditText(this).apply {
            hint = s(R.string.cl_name)
            contentDescription = s(R.string.cl_name)
            setTextColor(getProperTextColor())
            isSingleLine = true
        }
        box.addView(url)
        box.addView(name)
        getAlertDialogBuilder()
            .setPositiveButton(R.string.cl_next) { _, _ ->
                val address = url.text.toString().trim()
                if (!CalendarLinks.looksLikeLink(address)) {
                    toast(R.string.cl_bad_address)
                    return@setPositiveButton
                }
                val title = name.text.toString().trim().ifEmpty { Uri.parse(CalendarLinks.clean(address)).host ?: s(R.string.cl_links) }
                // on a phone joined to the server, an admin can add it for the household (the server checks it)
                if (Connect.client(this).isJoined && HouseholdCalendars.isAdmin(this)) {
                    org.plentysoftware.ui.PlentyDialogs.choose(this, s(R.string.cl_add), null, listOf(
                        org.plentysoftware.ui.PlentyChoice(s(R.string.cl_for_household), s(R.string.cl_for_household_info)) { addToServer(title, address) },
                        org.plentysoftware.ui.PlentyChoice(s(R.string.cl_for_phone), s(R.string.cl_for_phone_info)) { addHere(title, address) },
                    ))
                } else addHere(title, address)
            }
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .apply { setupDialogStuff(box, this, titleText = s(R.string.cl_add)) }
    }

    private fun addToServer(title: String, address: String) {
        toast(R.string.cl_refreshing)
        org.fossify.commons.helpers.ensureBackgroundThread {
            val problem = try {
                Connect.client(this).call("POST", "/api/v1/web/links", kotlinx.serialization.json.buildJsonObject {
                    put("url", kotlinx.serialization.json.JsonPrimitive(address))
                    put("name", kotlinx.serialization.json.JsonPrimitive(title))
                    put("refresh", kotlinx.serialization.json.JsonPrimitive("daily"))
                })
                null
            } catch (e: Exception) {
                e.message ?: e.javaClass.simpleName
            }
            runOnUiThread {
                toast(problem ?: s(R.string.cl_added_server))
                if (problem == null) org.plentysoftware.connect.ConnectSync.soon(this, 5)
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

    // ------------------------------------------------------------------ accounts

    private fun accounts(): SettingsPage {
        val client = Connect.client(this)
        val davx = try {
            packageManager.getPackageInfo(DAVX, 0)
            true
        } catch (_: Exception) {
            false
        }
        return SettingsPage(
            ACCOUNTS, s(R.string.cs_accounts), org.fossify.commons.R.drawable.plenty_ic_person, s(R.string.cs_accounts_desc), listOf(
                SettingsSection(
                    s(org.fossify.commons.R.string.plenty_connect_recommended), listOf(
                        SettingsRow.Page(s(org.fossify.commons.R.string.plenty_connect), org.fossify.commons.R.drawable.plenty_ic_sync, ConnectPage.ID, summary = {
                            if (client.isJoined) getString(org.fossify.commons.R.string.plenty_connect_connected, client.serverName ?: "")
                            else s(org.fossify.commons.R.string.plenty_connect_not_set_up)
                        }),
                    )
                ),
                SettingsSection(s(R.string.cs_phone_accounts), options.caldavRows()),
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

    private fun about() = SettingsPage(
        ABOUT, s(R.string.cs_about), org.fossify.commons.R.drawable.plenty_ic_about, s(R.string.cs_about_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.cs_version), value = { BuildConfig.VERSION_NAME }) {},
                    SettingsRow.Action(s(R.string.cs_licence), value = { s(R.string.cs_licence_value) }) { openLink(it, "$REPO/blob/main/LICENSE") },
                    SettingsRow.Action(s(R.string.cs_source), value = { REPO.removePrefix("https://") }) { openLink(it, REPO) },
                    SettingsRow.Action(s(R.string.cs_built_on), value = { s(R.string.cs_built_on_value) }) { openLink(it, "https://fossify.org") },
                )
            ),
        )
    )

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
        private const val OUTSIDE_ALIAS = "org.plentysoftware.calendar.SettingsFromOutside"
        const val LINKS = "links"
        const val LINK = "link:"
        const val ACCOUNTS = "accounts"
        const val ABOUT = "about"
        private const val DAVX = "at.bitfire.davdroid"
        private const val REPO = "https://github.com/plentysoftware/plenty-calendar"
    }
}
