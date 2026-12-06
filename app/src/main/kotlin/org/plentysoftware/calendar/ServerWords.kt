package org.plentysoftware.calendar

import android.content.Context
import org.fossify.calendar.R
import org.plentysoftware.connect.ConnectClient

/**
 * What to say when the server turns something down, in plain words. The server's own message is plain already, so
 * it's used when there's no better one; a few answers get words of their own (an old server, an admin's switch).
 */
object ServerWords {
    fun of(context: Context, e: Throwable): String {
        val c = e as? ConnectClient.ConnectException
        val code = c?.code
        val words = when {
            c == null -> null
            code == "share-links-off" -> R.string.sw_share_links_off
            code == "link-address" -> R.string.sw_link_address
            code == "link-url" -> R.string.sw_link_url
            code == "link" -> R.string.sw_link
            code == "too-many" -> null
            code == "not-owner" -> R.string.sw_not_owner
            code == "update-app" || c.status == 426 -> R.string.sw_update_app
            code == "slow" || c.status == 429 -> R.string.sw_slow
            // a server from before 0.20.0 doesn't know the request ("Nothing here.")
            c.status == 404 && code == "not-found" && (e.message.isNullOrBlank() || e.message == "Nothing here.") -> R.string.sw_update_server
            else -> null
        }
        return words?.let { context.getString(it) } ?: e.message?.takeIf { it.isNotBlank() } ?: context.getString(R.string.cs_link_problem)
    }
}
