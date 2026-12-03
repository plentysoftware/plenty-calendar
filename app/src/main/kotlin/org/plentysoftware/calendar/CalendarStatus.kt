package org.plentysoftware.calendar

import android.content.Context
import org.plentysoftware.connect.Connect
import org.plentysoftware.share.Sharing
import org.fossify.calendar.R
import org.fossify.calendar.models.CalendarEntity

/**
 * What a calendar is, in a few words, the same everywhere it's listed (picking a calendar for an event, the Calendars
 * panel, the event screen): "Synced", "Synced · shared with Emily (can edit)", "On this phone only", "Emily's · you
 * can edit", "Household · view only", "Home Assistant", "Calendar link", or the phone account it's synced with.
 *
 * Reads only this app's settings (never the database), so it's fine on any thread. Give it calendars already read.
 */
object CalendarStatus {
    enum class Group { YOURS, SHARED_WITH_YOU, HOME_ASSISTANT, LINKS, ACCOUNTS }

    /** Everything needed to describe a set of calendars, read once. */
    class Facts(context: Context) {
        val joined = Connect.client(context).isJoined
        val synced = Connect.lastSync(context) > 0
        val local = HouseholdCalendars.localOnly(context)
        val house = HouseholdCalendars.houseCaps(context)
        val ha = HouseholdCalendars.haCaps(context)
        val links = CalendarLinks.all(context).map { it.calendarId }.toSet()
        val names = Connect.client(context).people.toMap()
    }

    fun group(f: Facts, c: CalendarEntity): Group {
        val id = c.id ?: return Group.YOURS
        return when {
            c.isSyncedCalendar() -> Group.ACCOUNTS
            id in f.ha -> Group.HOME_ASSISTANT
            id in f.links || f.house[id]?.kind == "link" -> Group.LINKS
            f.house[id]?.owner?.isNotEmpty() == true -> Group.SHARED_WITH_YOU
            else -> Group.YOURS
        }
    }

    fun groupTitle(context: Context, g: Group) = context.getString(
        when (g) {
            Group.YOURS -> R.string.cs_group_yours
            Group.SHARED_WITH_YOU -> R.string.cs_group_shared
            Group.HOME_ASSISTANT -> R.string.cs_group_ha
            Group.LINKS -> R.string.cs_group_links
            Group.ACCOUNTS -> R.string.cs_group_accounts
        }
    )

    /** Can events be added to it here? (Not to view only ones, Home Assistant ones that don't allow it, or links.) */
    fun canAdd(f: Facts, c: CalendarEntity): Boolean {
        val id = c.id ?: return true
        return when {
            c.isSyncedCalendar() -> true
            id in f.ha -> f.ha[id]?.add == true
            id in f.links || f.house[id]?.kind == "link" -> false
            f.house[id] != null -> f.house[id]!!.edit
            else -> true
        }
    }

    fun of(context: Context, f: Facts, c: CalendarEntity): String {
        val id = c.id ?: return ""
        fun s(res: Int, vararg a: Any) = context.getString(res, *a)
        if (c.isSyncedCalendar()) return s(R.string.cs_status_account, c.caldavEmail.ifEmpty { c.caldavDisplayName })
        f.ha[id]?.let { return s(if (it.any) R.string.cs_status_ha_edit else R.string.cs_status_ha_view) }
        if (id in f.links) return s(R.string.cs_status_link_phone)
        f.house[id]?.let { h ->
            if (h.kind == "link") return s(R.string.cs_status_link_server, who(context, f, h.owner))
            if (h.owner.isEmpty()) return s(R.string.cs_status_other_phone)
            return s(if (h.edit) R.string.cs_status_theirs_edit else R.string.cs_status_theirs_view, who(context, f, h.owner))
        }
        if (id in f.local) return s(R.string.cs_status_phone_only)
        if (!f.joined) return s(R.string.cs_status_not_connected)
        if (!f.synced) return s(R.string.cs_status_not_synced)
        val share = HouseholdCalendars.shareOf(context, id)
        return if (Sharing.isShared(share)) s(R.string.cs_status_synced_shared, Sharing.label(context, share)) else s(R.string.cs_status_synced)
    }

    private fun who(context: Context, f: Facts, owner: String) =
        if (owner == "household") context.getString(R.string.cs_the_household_name) else f.names[owner] ?: context.getString(org.fossify.commons.R.string.plenty_share_someone)

    /** Calendars in the order they're listed: yours, shared with you, Home Assistant, links, phone accounts; then by name. */
    fun sorted(f: Facts, all: List<CalendarEntity>) = all.sortedWith(compareBy({ group(f, it).ordinal }, { it.getDisplayTitle().lowercase() }))
}
