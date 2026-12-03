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
 * Plenty Calendar's settings, the same layout as every Plenty app: calendar links, household calendars, new
 * events, views, reminders, widgets, accounts and phone calendars, your data, then the shared pages.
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
            runOnUiThread {
                calendars = list
                if (!isDestroyed) screen.draw()
            }
        }
    }

    private var calendars: List<org.fossify.calendar.models.CalendarEntity> = emptyList()

    private fun s(id: Int) = getString(id)

    private fun page(id: String): SettingsPage? = when {
        id == PlentySettingsScreen.MAIN -> main()
        id == LINKS -> links()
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
        id == HOUSEHOLD -> household()
        options.page(id) != null -> options.page(id)
        else -> SharedPages.shared(this, id) { screen.draw() }
    }

    private fun main(): SettingsPage {
        SharedPages.issuesUrl = "$REPO/issues"
        SharedPages.usesHomeAssistant = true
        return SharedPages.main(
            context = this,
            icon = org.fossify.commons.R.drawable.plenty_ic_home,
            description = s(R.string.cs_settings_desc),
            appSections = listOf(
                SettingsSection(
                    s(R.string.csl_calendars), listOf(
                        SettingsRow.Page(s(R.string.cl_links), org.fossify.commons.R.drawable.plenty_ic_globe, LINKS, summary = {
                            // this phone's links and the household's from the server, which show here too
                            (CalendarLinks.all(this).size + HouseholdCalendars.houseCaps(this).count { it.value.kind == "link" })
                                .let { if (it == 0) s(R.string.cl_none) else resources.getQuantityString(R.plurals.cl_count, it, it) }
                        }),
                        SettingsRow.Page(s(R.string.ch_household), org.fossify.commons.R.drawable.plenty_ic_home, HOUSEHOLD, summary = {
                            HouseholdCalendars.sharedCount(this, calendars).takeIf { it > 0 }?.let { resources.getQuantityString(R.plurals.ch_sharing, it, it) }
                        }),
                    ) + options.mainRows() + listOf(
                        org.plentysoftware.ui.DefaultAppGuide.row(this, org.plentysoftware.ui.DefaultAppGuide.CALENDAR),
                    )
                ),
            ),
            notificationRows = options.notificationRows(),
            connectRows = listOf<SettingsRow>(
                SettingsRow.Page(s(R.string.cs_accounts), org.fossify.commons.R.drawable.plenty_ic_person, ACCOUNTS),
            ) + options.dataRows(),
            backupRows = options.backupRows(),
            dataPage = CalendarOptions.DATA,
            helpUrl = "$REPO#readme",
            aboutPage = ABOUT,
        )
    }

    // ------------------------------------------------------------------ household calendars

    private fun household(): SettingsPage {
        val mirrors = HouseholdCalendars.mirrorIds(this)
        val links = CalendarLinks.all(this).map { it.calendarId }.toSet()
        val own = calendars.filter { !it.isSyncedCalendar() && it.id !in mirrors && it.id !in links }
        val joined = org.plentysoftware.connect.Connect.client(this).isJoined
        val local = HouseholdCalendars.localOnly(this)
        // each of your calendars: where it's kept and who sees it (tap to change, or for its link)
        val rows: List<SettingsRow> = own.map { c ->
            SettingsRow.Action(
                title = c.title,
                value = {
                    when {
                        c.id in local -> s(org.fossify.commons.R.string.plenty_share_on_phone)
                        org.plentysoftware.share.Sharing.isShared(HouseholdCalendars.shareOf(this, c.id!!)) -> org.plentysoftware.share.Sharing.label(this, HouseholdCalendars.shareOf(this, c.id!!))
                        else -> s(org.fossify.commons.R.string.plenty_share_only_you)
                    }
                },
            ) { a -> org.fossify.calendar.dialogs.EditCalendarDialog(a, c.copy()) { refreshCalendars() } }
        } + SettingsRow.Action(s(R.string.cs_new_calendar), icon = org.fossify.commons.R.drawable.plenty_ic_home) { a ->
            org.fossify.calendar.dialogs.EditCalendarDialog(a) { refreshCalendars() }
        }
        val caps = HouseholdCalendars.houseCaps(this)
        fun row(c: org.fossify.calendar.models.CalendarEntity, cap: HouseholdCalendars.HouseCaps) =
            SettingsRow.Action(c.title, value = { s(if (cap.edit) org.fossify.commons.R.string.plenty_share_edit else org.fossify.commons.R.string.plenty_share_view) }) { a ->
                org.fossify.calendar.dialogs.EditCalendarDialog(a, c.copy()) { refreshCalendars() }
            }
        // someone else's or the household's (not links: they're on the Calendar links page)
        val shared: List<SettingsRow> = calendars.filter { it.id in mirrors }.mapNotNull { c ->
            caps[c.id]?.takeIf { it.owner.isNotEmpty() && it.kind != "link" }?.let { row(c, it) }
        }
        // yours, from another of your phones: not shared with you, so listed on their own
        val otherPhones: List<SettingsRow> = calendars.filter { it.id in mirrors }.mapNotNull { c ->
            caps[c.id]?.takeIf { it.owner.isEmpty() && it.kind != "link" }?.let { row(c, it) }
        }
        return SettingsPage(
            HOUSEHOLD, s(R.string.ch_household), org.fossify.commons.R.drawable.plenty_ic_home, s(R.string.ch_household_desc), listOfNotNull(
                SettingsSection(s(R.string.ch_share_label), rows),
                SettingsSection(s(R.string.ch_shared_with_you), shared).takeIf { shared.isNotEmpty() },
                SettingsSection(s(R.string.ch_other_phones), otherPhones).takeIf { otherPhones.isNotEmpty() },
                SettingsSection(s(R.string.ch_ha_label), haRows()).takeIf { it.rows.isNotEmpty() },
                SettingsSection(
                    null, listOf(
                        SettingsRow.Note(s(if (joined) R.string.ch_note else R.string.ch_not_joined)),
                        SettingsRow.Page(s(org.fossify.commons.R.string.plenty_connect), org.fossify.commons.R.drawable.plenty_ic_sync, ConnectPage.ID, visible = { !joined }),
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

    private fun links(): SettingsPage {
        val links = CalendarLinks.all(this)
        val rows = ArrayList<SettingsRow>()
        links.forEach { link ->
            rows.add(SettingsRow.Page(link.name, org.fossify.commons.R.drawable.plenty_ic_globe, LINK + link.id, summary = { status(link) }))
        }
        if (links.isEmpty()) rows.add(SettingsRow.Note(s(R.string.cl_none_here)))
        // the household's links: the server checks them, and they show on everyone's phone it's shared with
        val fromServer = HouseholdCalendars.houseCaps(this).filterValues { it.kind == "link" }.mapNotNull { (local, cap) ->
            calendars.firstOrNull { it.id == local }?.let { cal ->
                SettingsRow.Action(cal.title, value = { org.plentysoftware.share.Sharing.label(this, cap.share) }, icon = org.fossify.commons.R.drawable.plenty_ic_globe) {
                    toast(R.string.cl_server_change)
                }
            }
        }
        return SettingsPage(
            LINKS, s(R.string.cl_links), org.fossify.commons.R.drawable.plenty_ic_globe, s(R.string.cl_links_desc), listOfNotNull(
                fromServer.takeIf { it.isNotEmpty() }?.let { SettingsSection(s(R.string.cl_from_server), it) },
                SettingsSection(s(R.string.cl_this_phone), rows),
                SettingsSection(null, listOf(SettingsRow.Action(s(R.string.cl_add)) { addLink() })),
                SettingsSection(
                    null, listOf(
                        SettingsRow.Action(s(R.string.cl_refresh_all), visible = { links.isNotEmpty() }) { refresh(null) },
                        SettingsRow.Note(s(R.string.cl_note)),
                    )
                ),
            )
        )
    }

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
                SettingsSection(
                    "DAVx⁵", listOf(
                        SettingsRow.Note(s(R.string.cs_davx_note)),
                        if (davx) {
                            SettingsRow.Action(s(R.string.cs_open_davx)) { packageManager.getLaunchIntentForPackage(DAVX)?.let { i -> startActivity(i) } }
                        } else {
                            SettingsRow.Action(s(R.string.cs_get_davx)) { openLink(it, "https://f-droid.org/packages/$DAVX/") }
                        },
                        SettingsRow.Page(s(R.string.cs_phone_calendars), org.fossify.commons.R.drawable.plenty_ic_sync, CalendarOptions.CALDAV),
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
        const val HOUSEHOLD = "household"
        const val LINKS = "links"
        const val LINK = "link:"
        const val ACCOUNTS = "accounts"
        const val ABOUT = "about"
        private const val DAVX = "at.bitfire.davdroid"
        private const val REPO = "https://github.com/plentysoftware/plenty-calendar"
    }
}
