package org.plentysoftware.calendar

import android.app.Activity
import android.content.res.ColorStateList
import android.graphics.drawable.GradientDrawable
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.CheckBox
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyUi
import org.fossify.calendar.R
import org.fossify.commons.extensions.getProperPrimaryColor
import org.fossify.commons.extensions.getProperTextColor

/**
 * The rows calendars are listed with, the same everywhere: a colour dot, the name, what it is underneath ("Synced",
 * "Sarah's · view only"…), and on the right a tick (the one picked) or a tick box (shown or hidden). Plus the
 * highlighted New calendar button and the small group headings.
 */
object CalendarRows {
    fun accent(a: Activity) = PlentyTheme.readableAccent(a.getProperPrimaryColor(), PlentyUi.cardColor(a), PlentyTheme.highContrast(a))

    private fun dot(a: Activity, colour: Int) = View(a).apply {
        val size = PlentyUi.dp(a, 22)
        layoutParams = LinearLayout.LayoutParams(size, size).apply { marginEnd = PlentyUi.dp(a, 14) }
        background = GradientDrawable().apply { shape = GradientDrawable.OVAL; setColor(colour) }
        importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
    }

    private fun words(a: Activity, name: String, status: String?) = LinearLayout(a).apply {
        orientation = LinearLayout.VERTICAL
        layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f)
        addView(PlentyUi.text(a, name, 1f))
        if (!status.isNullOrEmpty()) addView(PlentyUi.text(a, status, 0.8f).apply { alpha = 0.7f })
    }

    private fun base(a: Activity) = LinearLayout(a).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        minimumHeight = PlentyUi.dp(a, if (PlentyTheme.bigTouch(a)) 64 else 56)
        setPadding(PlentyUi.dp(a, 16), PlentyUi.dp(a, 8), PlentyUi.dp(a, 12), PlentyUi.dp(a, 8))
        isClickable = true
        isFocusable = true
        val tv = android.util.TypedValue()
        a.theme.resolveAttribute(android.R.attr.selectableItemBackground, tv, true)
        foreground = a.getDrawable(tv.resourceId)
    }

    /** A calendar to pick: [picked] shows a tick. */
    fun pickRow(a: Activity, name: String, colour: Int, status: String?, picked: Boolean, enabled: Boolean = true, onClick: () -> Unit) = base(a).apply {
        addView(dot(a, colour))
        addView(words(a, name, status))
        if (picked) addView(ImageView(a).apply {
            setImageResource(org.fossify.commons.R.drawable.ic_check_vector)
            imageTintList = ColorStateList.valueOf(accent(a))
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        })
        if (picked) background = PlentyUi.rounded(a, PlentyTheme.mix(accent(a), PlentyUi.cardColor(a), 0.86f), 14)
        alpha = if (enabled) 1f else 0.45f
        isEnabled = enabled
        contentDescription = listOfNotNull(name, status, if (picked) a.getString(R.string.cs_picked) else null).joinToString(". ")
        setOnClickListener { onClick() }
    }

    /** A calendar on the settings Calendars page: tap to open it (name, colour, sharing, delete). */
    fun manageRow(a: Activity, name: String, colour: Int, status: String?, onClick: () -> Unit) = base(a).apply {
        addView(dot(a, colour))
        addView(words(a, name, status))
        addView(ImageView(a).apply {
            setImageResource(org.fossify.commons.R.drawable.ic_chevron_right_vector)
            imageTintList = ColorStateList.valueOf(a.getProperTextColor())
            alpha = 0.5f
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            layoutParams = LinearLayout.LayoutParams(PlentyUi.dp(a, 24), PlentyUi.dp(a, 24))
        })
        contentDescription = listOfNotNull(name, status).joinToString(". ")
        setOnClickListener { onClick() }
    }

    /** A calendar to show or hide: a tick box on the right. */
    fun showRow(a: Activity, name: String, colour: Int, status: String?, shown: Boolean, onMore: (() -> Unit)? = null, onChange: (Boolean) -> Unit) = base(a).apply {
        addView(dot(a, colour))
        addView(words(a, name, status))
        val box = CheckBox(a).apply {
            isChecked = shown
            buttonTintList = ColorStateList.valueOf(accent(a))
            isClickable = false
            isFocusable = false
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }
        addView(box)
        // ⋮: edit, send a copy or delete it (easy to find: holding the row does the same)
        if (onMore != null) addView(ImageView(a).apply {
            setImageResource(org.fossify.commons.R.drawable.ic_three_dots_vector)
            imageTintList = ColorStateList.valueOf(a.getProperTextColor())
            val pad = PlentyUi.dp(a, 12)
            setPadding(pad, pad, pad, pad)
            layoutParams = LinearLayout.LayoutParams(PlentyUi.dp(a, 48), PlentyUi.dp(a, 48))
            contentDescription = a.getString(R.string.cp_options_for, name)
            isClickable = true
            isFocusable = true
            val tv = android.util.TypedValue()
            a.theme.resolveAttribute(android.R.attr.selectableItemBackgroundBorderless, tv, true)
            background = a.getDrawable(tv.resourceId)
            setOnClickListener { onMore() }
        })
        fun describe() {
            contentDescription = listOfNotNull(name, status, a.getString(if (box.isChecked) R.string.cs_shown else R.string.cs_hidden)).joinToString(". ")
        }
        describe()
        setOnClickListener {
            box.isChecked = !box.isChecked
            describe()
            onChange(box.isChecked)
        }
    }

    /** A group's small heading, with optional words on the right ("Read only", "On this phone only"). */
    fun heading(a: Activity, text: String, note: String? = null, inset: Int = 16): View {
        val title = PlentyUi.text(a, text, 0.85f, accent(a), bold = true).apply {
            isFocusable = true
            androidx.core.view.ViewCompat.setAccessibilityHeading(this, true)
            if (note != null) contentDescription = "$text. $note"
        }
        if (note == null) return title.apply { setPadding(PlentyUi.dp(a, inset), PlentyUi.dp(a, 16), PlentyUi.dp(a, inset), PlentyUi.dp(a, 6)) }
        return LinearLayout(a).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.BOTTOM
            setPadding(PlentyUi.dp(a, inset), PlentyUi.dp(a, 16), PlentyUi.dp(a, inset), PlentyUi.dp(a, 6))
            addView(title, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            addView(PlentyUi.text(a, note, 0.8f).apply {
                alpha = 0.72f
                importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            })
        }
    }

    /** The rounded card a group's rows sit in, as on the settings pages. */
    fun card(a: Activity) = LinearLayout(a).apply {
        orientation = LinearLayout.VERTICAL
        setPadding(0, PlentyUi.dp(a, 4), 0, PlentyUi.dp(a, 4))
        background = PlentyUi.rounded(a, PlentyUi.cardColor(a), 20)
        clipToOutline = true
        layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
            setMargins(PlentyUi.dp(a, 16), 0, PlentyUi.dp(a, 16), 0)
        }
    }

    /** The highlighted "+ New calendar" button (and the plainer ones beside it, [filled] = false). */
    fun button(a: Activity, text: String, filled: Boolean = true, onClick: () -> Unit) = TextView(a).apply {
        val accent = accent(a)
        this.text = if (filled) "+  $text" else text
        textSize = 16f
        gravity = Gravity.CENTER
        setTypeface(typeface, android.graphics.Typeface.BOLD)
        setTextColor(if (filled) PlentyTheme.onColor(accent) else accent)
        background = if (filled) PlentyUi.rounded(a, accent, 24) else PlentyUi.rounded(a, android.graphics.Color.TRANSPARENT, 24, stroke = accent)
        minHeight = PlentyUi.dp(a, 52)
        setPadding(PlentyUi.dp(a, 16), PlentyUi.dp(a, 12), PlentyUi.dp(a, 16), PlentyUi.dp(a, 12))
        isClickable = true
        isFocusable = true
        contentDescription = text
        layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
            setMargins(PlentyUi.dp(a, 16), PlentyUi.dp(a, 10), PlentyUi.dp(a, 16), 0)
        }
        setOnClickListener { onClick() }
    }

    @Suppress("unused")
    private fun textColour(a: Activity) = a.getProperTextColor()
}
