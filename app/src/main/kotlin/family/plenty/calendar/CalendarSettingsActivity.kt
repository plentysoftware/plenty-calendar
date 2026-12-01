package family.plenty.calendar

import org.fossify.calendar.extensions.eventsHelper
import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.text.format.DateUtils
import android.widget.EditText
import android.widget.LinearLayout
import family.plenty.connect.Connect
import family.plenty.settings.ColourDialog
import family.plenty.settings.ConnectPage
import family.plenty.settings.PlentySettingsScreen
import family.plenty.settings.SettingsPage
import family.plenty.settings.SettingsRow
import family.plenty.settings.SettingsSection
import family.plenty.settings.SharedPages
import family.plenty.theme.PlentyTheme
import org.fossify.calendar.BuildConfig
import org.fossify.calendar.R
import org.fossify.calendar.activities.SettingsActivity
import org.fossify.calendar.activities.SimpleActivity
import org.fossify.commons.dialogs.ConfirmationDialog
import org.fossify.commons.extensions.getAlertDialogBuilder
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setupDialogStuff
import org.fossify.commons.extensions.toast

/**
 * Plenty Calendar's settings, Restock style: calendar links, accounts and sync, Make it yours and
 * Accessibility, with Fossify Calendar's own detailed settings one tap away under "Calendar options".
 */
class CalendarSettingsActivity : SimpleActivity() {
    private lateinit var screen: PlentySettingsScreen

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        screen = PlentySettingsScreen(this, ::page) { row ->
            if (SharedPages.changesLook(row, this)) recreate()
        }
        screen.onCreate()
    }

    override fun onResume() {
        super.onResume()
        screen.onResume()
        // the calendar list comes from the database, which can't be read on the main thread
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
        id == SharedPages.MAKE_IT_YOURS -> SharedPages.makeItYours(this)
        id == SharedPages.ACCESSIBILITY -> SharedPages.accessibility(this)
        id == SharedPages.PRIVACY -> SharedPages.privacy(this, redraw = { screen.draw() })
        id == SharedPages.ADVANCED -> SharedPages.advanced(this)
        id == HOUSEHOLD -> household()
        else -> null
    }

    private fun main() = SettingsPage(
        PlentySettingsScreen.MAIN, s(org.fossify.commons.R.string.settings), org.fossify.commons.R.drawable.plenty_ic_home, s(R.string.cs_settings_desc), listOf(
            SettingsSection(
                s(R.string.csl_calendars), listOf(
                    SettingsRow.Page(s(R.string.cl_links), org.fossify.commons.R.drawable.plenty_ic_globe, LINKS, summary = {
                        CalendarLinks.all(this).size.let { if (it == 0) s(R.string.cl_none) else resources.getQuantityString(R.plurals.cl_count, it, it) }
                    }),
                    SettingsRow.Page(s(R.string.ch_household), org.fossify.commons.R.drawable.plenty_ic_home, HOUSEHOLD, summary = {
                        HouseholdCalendars.shared(this).size.takeIf { it > 0 }?.let { resources.getQuantityString(R.plurals.ch_sharing, it, it) }
                    }),
                    SettingsRow.Action(s(R.string.cs_options)) {
                        startActivity(Intent(this, SettingsActivity::class.java))
                    },
                )
            ),
            SettingsSection(
                s(R.string.csl_look), listOf(
                    SettingsRow.Page(s(org.fossify.commons.R.string.plenty_make_it_yours), org.fossify.commons.R.drawable.plenty_ic_palette, SharedPages.MAKE_IT_YOURS),
                    SettingsRow.Page(s(org.fossify.commons.R.string.plenty_accessibility), org.fossify.commons.R.drawable.plenty_ic_accessibility, SharedPages.ACCESSIBILITY),
                )
            ),
            SettingsSection(
                s(R.string.csl_data), listOf(
                    SettingsRow.Page(s(R.string.cs_accounts), org.fossify.commons.R.drawable.plenty_ic_sync, ACCOUNTS),
                    family.plenty.share.PlentyTransferActivity.row(this),
                    SettingsRow.Page(s(org.fossify.commons.R.string.plenty_privacy), org.fossify.commons.R.drawable.plenty_ic_lock, SharedPages.PRIVACY),
                    SettingsRow.Page(s(org.fossify.commons.R.string.plenty_advanced), org.fossify.commons.R.drawable.plenty_ic_key, SharedPages.ADVANCED),
                )
            ),
            SettingsSection(
                s(R.string.csl_help), listOf(
                    SettingsRow.Action(s(R.string.cs_feedback)) { openLink(it, "$REPO/issues") },
                    SettingsRow.Page(s(R.string.cs_about), org.fossify.commons.R.drawable.plenty_ic_about, ABOUT),
                )
            ),
        )
    )

    // ------------------------------------------------------------------ household calendars

    private fun household(): SettingsPage {
        val mirrors = HouseholdCalendars.mirrorIds(this)
        val links = CalendarLinks.all(this).map { it.calendarId }.toSet()
        val own = calendars.filter { !it.isSyncedCalendar() && it.id !in mirrors && it.id !in links }
        val joined = family.plenty.connect.Connect.client(this).isJoined
        val rows: List<SettingsRow> = own.map { c ->
            SettingsRow.Toggle(
                title = c.title,
                get = { c.id in HouseholdCalendars.shared(this) },
                set = { on ->
                    HouseholdCalendars.setShared(this, c.id!!, on)
                    CalendarSync.maybeSync(this, force = true)
                },
            )
        }
        return SettingsPage(
            HOUSEHOLD, s(R.string.ch_household), org.fossify.commons.R.drawable.plenty_ic_home, s(R.string.ch_household_desc), listOf(
                SettingsSection(s(R.string.ch_share_label), rows.ifEmpty { listOf(SettingsRow.Note(s(R.string.ch_none_own))) }),
                SettingsSection(
                    null, listOf(
                        SettingsRow.Note(s(if (joined) R.string.ch_note else R.string.ch_not_joined)),
                        SettingsRow.Page(s(org.fossify.commons.R.string.plenty_connect), org.fossify.commons.R.drawable.plenty_ic_sync, ConnectPage.ID, visible = { !joined }),
                    )
                ),
            )
        )
    }

    // ------------------------------------------------------------------ calendar links

    private fun links(): SettingsPage {
        val links = CalendarLinks.all(this)
        val rows = ArrayList<SettingsRow>()
        links.forEach { link ->
            rows.add(SettingsRow.Page(link.name, org.fossify.commons.R.drawable.plenty_ic_globe, LINK + link.id, summary = { status(link) }))
        }
        rows.add(SettingsRow.Action(s(R.string.cl_add)) { addLink() })
        return SettingsPage(
            LINKS, s(R.string.cl_links), org.fossify.commons.R.drawable.plenty_ic_globe, s(R.string.cl_links_desc), listOf(
                SettingsSection(null, rows),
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
            DateUtils.getRelativeTimeSpanString(link.fetched, System.currentTimeMillis(), DateUtils.MINUTE_IN_MILLIS)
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
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .apply { setupDialogStuff(box, this, titleText = s(R.string.cl_add)) }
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
            ACCOUNTS, s(R.string.cs_accounts), org.fossify.commons.R.drawable.plenty_ic_sync, s(R.string.cs_accounts_desc), listOf(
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
                        SettingsRow.Action(s(R.string.cs_phone_calendars), s(R.string.cs_phone_calendars_info)) {
                            startActivity(Intent(this, SettingsActivity::class.java))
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
        const val HOUSEHOLD = "household"
        const val LINKS = "links"
        const val LINK = "link:"
        const val ACCOUNTS = "accounts"
        const val ABOUT = "about"
        private const val DAVX = "at.bitfire.davdroid"
        private const val REPO = "https://github.com/d-plenty/plenty-calendar"
    }
}
