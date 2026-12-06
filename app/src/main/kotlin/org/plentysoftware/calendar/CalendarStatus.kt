package org.plentysoftware.calendar

import android.content.Context
import org.plentysoftware.connect.Connect
import org.plentysoftware.share.Sharing
import org.fossify.calendar.R
import org.fossify.calendar.models.CalendarEntity

/**
 * What a calendar is, in a few words, the same everywhere it's listed (picking a calendar for an event, the Calendars
 * panel, the event screen): "Synced", "Synced · shared with Sarah (can edit)", "On this phone only", "Sarah's · you
 * can edit", "Household · view only", "Home Assistant", "Calendar link", or the phone account it's synced with.
 *
 * Reads only this app's settings (never the database), so it's fine on any thread. Give it calendars already read.
 */
object CalendarStatus {
    /**
     * How calendars are grouped wherever they're listed (0.11): calendars on an account (your server, DAVx⁵ and
     * other phone accounts), shared ones (yours you've shared, and other people's shared with you), linked ones
     * (read-only web links), Home Assistant's, and local ones kept on this phone only.
     */
    enum class Group { ACCOUNT, SHARED, LINKED, HOME_ASSISTANT, LOCAL }

    /** Everything needed to describe a set of calendars, read once. */
    class Facts(context: Context) {
        val joined = Connect.client(context).isJoined
        val synced = Connect.lastSync(context) > 0
        val local = HouseholdCalendars.localOnly(context)
        val house = HouseholdCalendars.houseCaps(context)
        val ha = HouseholdCalendars.haCaps(context)
        val links = CalendarLinks.all(context).map { it.calendarId }.toSet()
        val names = Connect.client(context).people.toMap()
        val shares: Map<Long, String> = HouseholdCalendars.allShares(context)
        /** Calendar links on the server that you can change or remove (yours, or the household's for an admin). */
        val ownServerLinks: Set<Long> = house.filterValues { HouseholdCalendars.ownsServerLink(context, it) }.keys
    }

    fun group(f: Facts, c: CalendarEntity): Group {
        val id = c.id ?: return Group.LOCAL
        val house = f.house[id]
        return groupOf(
            account = c.isSyncedCalendar(),
            homeAssistant = id in f.ha,
            link = id in f.links || house?.kind == "link",
            mirror = house != null,
            theirs = house?.owner?.isNotEmpty() == true,
            phoneOnly = id in f.local,
            joined = f.joined,
            sharedByYou = house == null && f.shares[id]?.let { Sharing.isShared(it) } == true,
        )
    }

    /** The rule behind [group], on its own so it can be tested. */
    fun groupOf(
        account: Boolean, homeAssistant: Boolean, link: Boolean, mirror: Boolean, theirs: Boolean,
        phoneOnly: Boolean, joined: Boolean, sharedByYou: Boolean,
    ): Group = when {
        account -> Group.ACCOUNT
        homeAssistant -> Group.HOME_ASSISTANT
        link -> Group.LINKED
        mirror && theirs -> Group.SHARED
        // yours, from another of your phones: on your account
        mirror -> Group.ACCOUNT
        phoneOnly || !joined -> Group.LOCAL
        sharedByYou -> Group.SHARED
        else -> Group.ACCOUNT
    }

    fun groupTitle(context: Context, g: Group) = context.getString(
        when (g) {
            Group.ACCOUNT -> R.string.cs_group_account
            Group.SHARED -> R.string.cs_group_shared
            Group.LINKED -> R.string.cs_group_linked
            Group.HOME_ASSISTANT -> R.string.cs_group_ha
            Group.LOCAL -> R.string.cs_group_local
        }
    )

    /** The small words beside a group's heading ("Read only", "On this phone only"), or null. */
    fun groupNote(context: Context, g: Group): String? = when (g) {
        Group.LINKED -> context.getString(R.string.cs_group_linked_note)
        Group.LOCAL -> context.getString(R.string.cs_group_local_note)
        else -> null
    }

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

    /** Calendars in the order they're listed: account, shared, linked, Home Assistant, local; then by name. */
    fun sorted(f: Facts, all: List<CalendarEntity>) = all.sortedWith(compareBy({ group(f, it).ordinal }, { it.getDisplayTitle().lowercase() }))
}
