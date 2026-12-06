package org.plentysoftware.calendar

import android.content.Context
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import org.fossify.calendar.activities.SimpleActivity
import org.fossify.calendar.extensions.eventsDB
import org.fossify.calendar.extensions.eventsHelper
import org.fossify.calendar.helpers.IcsImporter
import org.fossify.calendar.models.CalendarEntity
import org.fossify.commons.helpers.ensureBackgroundThread
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.util.UUID

/**
 * Calendar links, built in (what ICSx⁵ does): a web address for a calendar (school terms, sport fixtures,
 * public holidays, a work roster) is fetched on a schedule and shown as its own calendar. Each link has its
 * own calendar here; every refresh replaces that calendar's events with what the link holds now.
 * Links are kept on this phone; they're fetched when the app opens and they're due, or with Refresh now.
 */
object CalendarLinks {
    @Serializable
    data class Link(
        val id: String = UUID.randomUUID().toString(),
        val name: String,
        val url: String,
        val color: Int,
        /** Hours between refreshes. */
        val every: Int = 24,
        val calendarId: Long = 0,
        val fetched: Long = 0,
        val problem: String? = null,
        val events: Int = 0,
    )

    const val MAX_BYTES = 5 * 1024 * 1024
    private val json = Json { ignoreUnknownKeys = true }
    private val lock = Any()

    private fun prefs(context: Context) = context.getSharedPreferences("plenty_calendar_links", Context.MODE_PRIVATE)

    fun all(context: Context): List<Link> = try {
        json.decodeFromString(prefs(context).getString("links", "[]")!!)
    } catch (_: Exception) {
        emptyList()
    }

    private fun save(context: Context, links: List<Link>) {
        prefs(context).edit().putString("links", json.encodeToString(links)).apply()
    }

    private fun update(context: Context, link: Link) = synchronized(lock) {
        save(context, all(context).map { if (it.id == link.id) link else it })
    }

    /** webcal:// links are plain https underneath. */
    fun clean(url: String): String {
        val u = url.trim()
        return when {
            u.startsWith("webcal://", true) -> "https://" + u.substring(9)
            u.startsWith("webcals://", true) -> "https://" + u.substring(10)
            else -> u
        }
    }

    /** A link as it's shown on screen: a password in it ("https://me:secret@…") is hidden. */
    fun shown(url: String): String = try {
        val u = java.net.URI(url)
        val info = u.rawUserInfo
        if (info.isNullOrEmpty() || !info.contains(':')) url else url.replaceFirst(info, info.substringBefore(':') + ":••••")
    } catch (_: Exception) {
        url
    }

    fun looksLikeLink(url: String) = clean(url).let { it.startsWith("https://", true) || it.startsWith("http://", true) }

    /** Adds a link (making its calendar) and fetches it. [done] gets a problem to show, or null. */
    fun add(activity: SimpleActivity, name: String, url: String, color: Int, every: Int, done: (String?) -> Unit) {
        ensureBackgroundThread {
            val calendar = CalendarEntity(null, name, color)
            val calendarId = activity.eventsHelper.insertOrUpdateCalendarSync(calendar)
            val link = Link(name = name, url = clean(url), color = color, every = every, calendarId = calendarId)
            synchronized(lock) { save(activity, all(activity) + link) }
            done(refreshSync(activity, link))
        }
    }

    /** Removes a link, its calendar and the calendar's events. */
    fun remove(activity: SimpleActivity, link: Link, done: () -> Unit) {
        ensureBackgroundThread {
            synchronized(lock) { save(activity, all(activity).filter { it.id != link.id }) }
            val calendar = activity.eventsHelper.getCalendarsSync().firstOrNull { it.id == link.calendarId }
            if (calendar != null) {
                activity.eventsHelper.deleteCalendars(arrayListOf(calendar), deleteEvents = true)
            }
            done()
        }
    }

    fun setEvery(context: Context, link: Link, every: Int) = update(context, link.copy(every = every))

    /** How often, as the server says it ("hourly", "daily", "weekly"), for hours between refreshes. */
    fun refreshWord(every: Int) = when {
        every <= 1 -> "hourly"
        every >= 168 -> "weekly"
        else -> "daily"
    }

    /**
     * "Share with family" (server 0.20.0): the server fetches the link from now on, and everyone in the household sees
     * it (view only). The link on this phone goes once the server has it; the server's copy comes on the next sync.
     * Returns a problem to show, or null. Call from a background thread.
     */
    fun moveToServer(activity: SimpleActivity, link: Link): String? {
        val client = org.plentysoftware.connect.Connect.client(activity)
        return try {
            client.call("POST", "/api/v1/links", kotlinx.serialization.json.buildJsonObject {
                put("name", kotlinx.serialization.json.JsonPrimitive(link.name))
                put("url", kotlinx.serialization.json.JsonPrimitive(link.url))
                put("color", kotlinx.serialization.json.JsonPrimitive(String.format("#%06X", link.color and 0xFFFFFF)))
                put("refresh", kotlinx.serialization.json.JsonPrimitive(refreshWord(link.every)))
                put("share", kotlinx.serialization.json.JsonPrimitive("household:view"))
                if (HouseholdCalendars.isAdmin(activity)) put("owner", kotlinx.serialization.json.JsonPrimitive("household"))
            })
            val gone = java.util.concurrent.CountDownLatch(1)
            remove(activity, link) { gone.countDown() }
            gone.await(30, java.util.concurrent.TimeUnit.SECONDS)
            org.plentysoftware.connect.ConnectSync.soon(activity, 2)
            null
        } catch (e: Exception) {
            ServerWords.of(activity, e)
        }
    }

    /** Refreshes the links that are due (or all, with [force]), in the background. */
    fun refreshDue(activity: SimpleActivity, force: Boolean = false, done: (() -> Unit)? = null) {
        ensureBackgroundThread {
            val now = System.currentTimeMillis()
            val due = all(activity).filter { force || now - it.fetched > it.every * 3_600_000L }
            due.forEach { refreshSync(activity, it) }
            if (due.isNotEmpty() || force) done?.invoke()
        }
    }

    /** Fetches one link now and replaces its calendar's events. Returns a problem to show, or null. */
    fun refreshSync(activity: SimpleActivity, link: Link): String? {
        val file = File(activity.cacheDir, "link-${link.id}.ics")
        val problem = try {
            download(link.url, file)
            // only a calendar replaces the events: an error page (or anything else) leaves the ones there now
            val head = file.bufferedReader().use { r -> CharArray(4096).let { b -> String(b, 0, maxOf(0, r.read(b))) } }.trimStart('\uFEFF', ' ', '\r', '\n', '\t')
            if (!head.startsWith("BEGIN:VCALENDAR", ignoreCase = true)) throw IllegalStateException(activity.getString(org.fossify.calendar.R.string.cl_not_a_calendar))
            // the link's calendar may have been deleted on the Calendars screen: make it again
            val calendarId = if (activity.eventsHelper.getCalendarsSync().any { it.id == link.calendarId }) {
                link.calendarId
            } else {
                activity.eventsHelper.insertOrUpdateCalendarSync(CalendarEntity(null, link.name, link.color))
            }
            activity.eventsHelper.deleteEventsAndTasksWithCalendarId(calendarId)
            val result = IcsImporter(activity).importEvents(file.absolutePath, calendarId, 0, overrideFileCalendars = true)
            val count = activity.eventsDB.getEventAndTasksIdsByCalendar(calendarId).size
            update(activity, link.copy(calendarId = calendarId, fetched = System.currentTimeMillis(), problem = null, events = count))
            AndroidCalendars.soon(activity)
            if (result == IcsImporter.ImportResult.IMPORT_FAIL) activity.getString(org.fossify.calendar.R.string.cl_not_a_calendar) else null
        } catch (e: Exception) {
            val message = e.message ?: activity.getString(org.fossify.calendar.R.string.cl_cant_fetch)
            update(activity, link.copy(problem = message, fetched = System.currentTimeMillis()))
            message
        } finally {
            file.delete()
        }
        return problem
    }

    private fun download(url: String, file: File) {
        var address = url
        repeat(5) {
            // https only, or http to an address on your own network (a name is looked up: every address it has must
            // be at home); a redirect is checked the same way, so it can't drop to plain http on the internet
            if (!org.plentysoftware.PlentyNet.safeToConnect(address)) {
                throw IllegalStateException("Calendar links have to start with https:// (or be on your own network), so nobody along the way can read or change them")
            }
            val connection = URL(address).openConnection() as HttpURLConnection
            connection.connectTimeout = 15_000
            connection.readTimeout = 20_000
            connection.instanceFollowRedirects = false
            connection.setRequestProperty("User-Agent", "PlentyCalendar (calendar link)")
            try {
                val code = connection.responseCode
                if (code in 300..399) {
                    address = URL(URL(address), connection.getHeaderField("Location") ?: throw IllegalStateException("Redirect without an address")).toString()
                    return@repeat
                }
                if (code !in 200..299) throw IllegalStateException("The link answered $code")
                connection.inputStream.use { input ->
                    file.outputStream().use { output ->
                        val buffer = ByteArray(16 * 1024)
                        var total = 0
                        while (true) {
                            val n = input.read(buffer)
                            if (n < 0) break
                            total += n
                            if (total > MAX_BYTES) throw IllegalStateException("This calendar is bigger than 5 MB")
                            output.write(buffer, 0, n)
                        }
                    }
                }
                return
            } finally {
                connection.disconnect()
            }
        }
        throw IllegalStateException("Too many redirects")
    }
}
