package org.plentysoftware.calendar

import java.security.MessageDigest
import java.util.Base64

/**
 * A short fingerprint of an event, to notice when it changes. Since 0.8.2 it's 96 bits of SHA-256 ("2:…"); before, it
 * was Java's 32-bit hashCode, where two different versions of an event could now and then look the same and a change
 * go unsent. Old fingerprints are still understood, so moving over sends nothing again.
 */
object EventPrint {
    private const val V2 = "2:"

    fun of(parts: List<Any?>): String {
        val digest = MessageDigest.getInstance("SHA-256").digest(join(parts).toByteArray(Charsets.UTF_8))
        return V2 + Base64.getUrlEncoder().withoutPadding().encodeToString(digest.copyOf(12))
    }

    fun matches(stored: String, parts: List<Any?>): Boolean = when {
        stored.isEmpty() -> false
        stored.startsWith(V2) -> stored == of(parts)
        else -> stored == join(parts).hashCode().toString()
    }

    private fun join(parts: List<Any?>) = parts.joinToString("\u0000")
}
