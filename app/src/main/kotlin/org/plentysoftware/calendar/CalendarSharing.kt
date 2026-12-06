package org.plentysoftware.calendar

import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.view.Gravity
import android.view.View
import android.widget.LinearLayout
import android.widget.TextView
import androidx.appcompat.app.AlertDialog
import org.plentysoftware.connect.Connect
import org.plentysoftware.share.ShareSheet
import org.plentysoftware.share.Sharing
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.choose
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.showPlenty
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
import org.fossify.calendar.R
import org.fossify.calendar.models.CalendarEntity
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread

/**
 * The sharing part of a calendar's dialog (new or changed): where it's kept (on your account, shared with family,
 * this phone only) and who it's shared with, and a view-only link anyone can add to any calendar app. Someone else's
 * calendar shows whose it is and what you can do with it.
 */
class CalendarSharing(private val activity: Activity, private val calendar: CalendarEntity?) {
    private val isNew = calendar?.id == null
    private val synced = (calendar?.caldavCalendarId ?: 0) != 0
    private val mirror = calendar?.id?.let { it in HouseholdCalendars.mirrorIds(activity) } == true
    private val linkCal = calendar?.id?.let { id -> CalendarLinks.all(activity).any { it.calendarId == id } } == true
    var share: String = calendar?.id?.let { HouseholdCalendars.shareOf(activity, it) } ?: Sharing.PRIVATE
        private set
    var place: ShareSheet.Place = when {
        calendar?.id != null && calendar.id in HouseholdCalendars.localOnly(activity) -> ShareSheet.Place.DEVICE
        Sharing.isShared(share) -> ShareSheet.Place.FAMILY
        else -> ShareSheet.Place.ACCOUNT
    }
        private set

    private val ink = activity.getProperTextColor()
    private val muted = PlentyTheme.mix(ink, activity.getProperBackgroundColor(), 0.4f)
    private fun dp(v: Int) = PlentyUi.dp(activity, v)
    private lateinit var shareRow: TextView
    private lateinit var shareInfo: TextView

    /** Adds the rows under the name and colour. Nothing for accounts' calendars (DAVx⁵) or calendar links. */
    fun addTo(holder: LinearLayout) {
        if (synced || linkCal) return
        if (mirror) {
            val cap = calendar?.id?.let { HouseholdCalendars.houseCaps(activity)[it] }
            if (cap != null) holder.addView(note(whose(cap)), lp())
            return
        }
        val (card, value) = card(activity.getString(R.string.cs_where_kept_label)) {
            ShareSheet.show(activity, activity.getString(org.fossify.commons.R.string.plenty_share_title), share, place,
                // a calendar already on your account stays there (this phone only is for new ones, or ones already here)
                allowDevice = isNew || place == ShareSheet.Place.DEVICE) { s, p ->
                share = s
                place = p
                draw()
            }
        }
        shareRow = value
        holder.addView(card, lp())
        shareInfo = note("")
        holder.addView(shareInfo, lp())
        if (!isNew && place != ShareSheet.Place.DEVICE && Connect.client(activity).isJoined) {
            holder.addView(card(activity.getString(R.string.cs_link_row)) { linkDialog() }.first, lp())
            holder.addView(note(activity.getString(R.string.cs_link_row_info)), lp())
        }
        draw()
    }

    private fun whose(cap: HouseholdCalendars.HouseCaps): String {
        if (cap.owner.isEmpty()) return activity.getString(R.string.cs_yours_other_phone)
        val who = if (cap.owner == "household") activity.getString(R.string.cs_the_household) else Connect.client(activity).people.toMap()[cap.owner]
            ?: activity.getString(org.fossify.commons.R.string.plenty_share_someone)
        return activity.getString(if (cap.edit) R.string.cs_theirs_edit else R.string.cs_theirs_view, who)
    }

    private fun draw() {
        if (!::shareRow.isInitialized) return
        val where = when (place) {
            ShareSheet.Place.DEVICE -> activity.getString(org.fossify.commons.R.string.plenty_place_device)
            ShareSheet.Place.FAMILY -> Sharing.label(activity, share)
            else -> activity.getString(org.fossify.commons.R.string.plenty_place_account)
        }
        shareRow.text = where
        shareRow.visibility = View.VISIBLE
        (shareRow.parent?.parent as? View)?.contentDescription = activity.getString(R.string.cs_where_kept, where) + ". " + activity.getString(R.string.cs_tap_to_change)
        shareInfo.text = activity.getString(when (place) {
            ShareSheet.Place.DEVICE -> org.fossify.commons.R.string.plenty_place_device_info
            ShareSheet.Place.FAMILY -> org.fossify.commons.R.string.plenty_place_family_info
            else -> if (Connect.client(activity).isJoined) org.fossify.commons.R.string.plenty_place_account_info else org.fossify.commons.R.string.plenty_place_account_not_joined
        })
    }

    /** After the calendar's saved (with its id): keeps where it's kept and who sees it, and sends it. */
    fun saved(id: Long) {
        if (synced || mirror || linkCal) return
        HouseholdCalendars.setLocalOnly(activity, id, place == ShareSheet.Place.DEVICE)
        HouseholdCalendars.setShare(activity, id, if (place == ShareSheet.Place.FAMILY) share else Sharing.PRIVATE)
        org.plentysoftware.connect.ConnectSync.soon(activity, 2)
    }

    /**
     * A card that's plainly something to tap: a small label, the current choice in bold underneath (when there is
     * one), and a › on the right. Returns the card and the text showing the choice.
     */
    private fun card(label: String, onClick: () -> Unit): Pair<LinearLayout, TextView> {
        val accent = PlentyTheme.textAccent(activity)
        val value = TextView(activity).apply {
            textSize = 16f
            setTextColor(ink)
            setTypeface(typeface, android.graphics.Typeface.BOLD)
            visibility = View.GONE
        }
        val words = LinearLayout(activity).apply {
            orientation = LinearLayout.VERTICAL
            layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
            addView(TextView(activity).apply {
                text = label
                textSize = 13f
                setTextColor(accent)
            })
            addView(value)
        }
        val box = LinearLayout(activity).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = dp(56)
            setPadding(dp(14), dp(10), dp(10), dp(10))
            background = PlentyUi.rounded(activity, PlentyTheme.mix(accent, PlentyUi.cardColor(activity), 0.92f), 16, stroke = PlentyTheme.mix(accent, PlentyUi.cardColor(activity), 0.55f))
            isClickable = true
            isFocusable = true
            foreground = android.util.TypedValue().let { tv ->
                activity.theme.resolveAttribute(android.R.attr.selectableItemBackground, tv, true)
                androidx.core.content.ContextCompat.getDrawable(activity, tv.resourceId)
            }
            contentDescription = label
            addView(words)
            addView(android.widget.ImageView(activity).apply {
                setImageResource(org.fossify.commons.R.drawable.ic_chevron_right_vector)
                setColorFilter(accent)
                importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            })
            setOnClickListener { onClick() }
        }
        return box to value
    }

    private fun note(text: String) = TextView(activity).apply {
        this.text = text
        textSize = 13f
        setTextColor(muted)
        setPadding(0, 0, 0, dp(8))
    }

    private fun lp() = LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(4) }

    // ------------------------------------------------------------ the link for any calendar app

    private fun linkDialog() {
        val id = calendar?.id ?: return
        activity.toast(R.string.cs_link_getting)
        ensureBackgroundThread {
            val client = Connect.client(activity)
            val answer: Result<JsonObject?> = runCatching {
                val record = HouseholdCalendars.ownRecord(client, id) ?: return@runCatching null
                val have = client.call("GET", "/api/v1/feeds/calendars/$record") as JsonObject
                if (have["token"]?.jsonPrimitive?.contentOrNull == null) null else have
            }
            activity.runOnUiThread {
                answer.onFailure { activity.toast(ServerWords.of(activity, it)) }
                answer.onSuccess { showLink(id, it) }
            }
        }
    }

    private fun call(id: Long, method: String, renew: Boolean = false, days: Int? = null, then: (JsonObject?) -> Unit) {
        ensureBackgroundThread {
            val r = runCatching {
                val client = Connect.client(activity)
                val record = HouseholdCalendars.ownRecord(client, id)!!
                client.call(method, "/api/v1/feeds/calendars/$record", if (method == "POST") buildJsonObject {
                    if (renew) put("renew", true)
                    // how long it works (server 0.20.0): 0 is "never ends"
                    if (days != null) put("expiresDays", days)
                } else null) as? JsonObject
            }
            activity.runOnUiThread {
                r.onFailure { activity.toast(ServerWords.of(activity, it)) }
                r.onSuccess { then(it) }
            }
        }
    }

    /**
     * How long a new link works, when the server can end links (server 0.20.0): never, or after a day, a week, a
     * month, three months or a year. Older servers' links never end, so nothing is asked.
     */
    private fun howLong(then: (Int?) -> Unit) {
        if (!HouseholdCalendars.has(activity, HouseholdCalendars.FEED_EXPIRY)) return then(null)
        val options = listOf(
            0 to R.string.cs_link_never, 1 to R.string.cs_link_1_day, 7 to R.string.cs_link_7_days,
            30 to R.string.cs_link_30_days, 90 to R.string.cs_link_90_days, 365 to R.string.cs_link_1_year,
        )
        PlentyDialogs.choose(activity, activity.getString(R.string.cs_link_how_long), activity.getString(R.string.cs_link_how_long_info),
            options.map { (d, words) -> org.plentysoftware.ui.PlentyChoice(activity.getString(words)) { then(d) } }, picked = 0)
    }

    private fun until(link: JsonObject): String? {
        val ms = link["expires"]?.jsonPrimitive?.contentOrNull?.toLongOrNull() ?: return null
        val date = java.text.DateFormat.getDateInstance(java.text.DateFormat.LONG).format(java.util.Date(ms))
        return activity.getString(R.string.cs_link_until, date)
    }

    private fun showLink(id: Long, link: JsonObject?) {
        val url = link?.get("url")?.jsonPrimitive?.contentOrNull
        if (url == null) {
            PlentyDialogs.show(activity, activity.getString(R.string.cs_link_title), activity.getString(R.string.cs_link_explain),
                activity.getString(R.string.cs_link_make), { howLong { days -> call(id, "POST", days = days) { showLink(id, it) } } }, activity.getString(android.R.string.cancel))
            return
        }
        val outside = link["outside"]?.jsonPrimitive?.contentOrNull == "true"
        val box = LinearLayout(activity).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(24), dp(4), dp(24), 0) }
        box.addView(TextView(activity).apply { text = activity.getString(R.string.cs_link_explain_short); setTextColor(ink); textSize = 14f })
        box.addView(TextView(activity).apply {
            text = url
            setTextIsSelectable(true)
            setTextColor(PlentyTheme.textAccent(activity))
            textSize = 13f
            typeface = android.graphics.Typeface.MONOSPACE
            setPadding(0, dp(12), 0, dp(12))
        })
        if (!outside) box.addView(TextView(activity).apply { text = activity.getString(R.string.cs_link_home_only); setTextColor(muted); textSize = 13f })
        until(link)?.let { words -> box.addView(TextView(activity).apply { text = words; setTextColor(muted); textSize = 13f; setPadding(0, dp(4), 0, 0) }) }
        val options = listOf(
            activity.getString(R.string.cs_link_copy) to {
                (activity.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager).setPrimaryClip(ClipData.newPlainText("calendar", url))
                activity.toast(R.string.cs_link_copied)
            },
            activity.getString(R.string.cs_link_send) to {
                activity.startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, url), activity.getString(R.string.cs_link_send)))
            },
            activity.getString(R.string.cs_link_new) to {
                PlentyDialogs.show(activity, activity.getString(R.string.cs_link_new), activity.getString(R.string.cs_link_new_info), activity.getString(R.string.cs_link_new),
                    { howLong { days -> call(id, "POST", renew = true, days = days) { showLink(id, it) } } }, activity.getString(android.R.string.cancel))
                Unit
            },
            activity.getString(R.string.cs_link_off) to {
                PlentyDialogs.show(activity, activity.getString(R.string.cs_link_off), activity.getString(R.string.cs_link_off_info), activity.getString(R.string.cs_link_off),
                    { call(id, "DELETE") { activity.toast(R.string.cs_link_is_off) } }, activity.getString(android.R.string.cancel))
                Unit
            },
        )
        options.forEach { (t, go) ->
            box.addView(TextView(activity).apply {
                text = t
                textSize = 15f
                setTextColor(PlentyTheme.textAccent(activity))
                setTypeface(typeface, android.graphics.Typeface.BOLD)
                minHeight = dp(48)
                gravity = Gravity.CENTER_VERTICAL
                isClickable = true
                setOnClickListener { go() }
            })
        }
        AlertDialog.Builder(activity).setTitle(R.string.cs_link_title).setView(box).setPositiveButton(R.string.cs_link_done, null).showPlenty(activity)
    }
}
