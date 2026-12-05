package org.plentysoftware.calendar

import android.annotation.SuppressLint
import android.app.Activity
import android.app.Dialog
import android.content.Context
import android.content.res.ColorStateList
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.ColorDrawable
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.core.view.AccessibilityDelegateCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.accessibility.AccessibilityNodeInfoCompat
import org.fossify.calendar.R
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperPrimaryColor
import org.fossify.commons.extensions.getProperTextColor
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyUi

/**
 * The bar along the bottom of the main screen, in the Plenty bottom bar's colours and curve: Calendars, the view
 * you're on (Month, Week…), a raised + in the middle, Today and Menu. They're buttons, not tabs: each opens a
 * small menu ([CalendarMenu]) or does one thing. Every icon and every label is centred in its own space.
 */
@SuppressLint("ViewConstructor")
class CalendarBar(context: Context) : LinearLayout(context) {
    class Item(val id: String, val icon: Int, val label: String)

    private val items = ArrayList<Pair<Item, LinearLayout>>()
    private var plus: FrameLayout? = null
    var onClick: ((String, View) -> Unit)? = null

    init {
        orientation = HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        clipChildren = false
        clipToPadding = false
        ViewCompat.setOnApplyWindowInsetsListener(this) { v, insets ->
            val bottom = insets.getInsets(WindowInsetsCompat.Type.navigationBars()).bottom
            val pad = PlentyUi.dp(context, if (PlentyUi.isShort(context)) 2 else 6)
            v.setPadding(PlentyUi.dp(context, 6), pad, PlentyUi.dp(context, 6), bottom + pad)
            insets
        }
        setPadding(PlentyUi.dp(context, 6), PlentyUi.dp(context, 6), PlentyUi.dp(context, 6), PlentyUi.dp(context, 6))
    }

    /** [left] and [right] go either side of the + (two each). */
    fun setItems(left: List<Item>, plusLabel: String, right: List<Item>) {
        removeAllViews()
        items.clear()
        left.forEach { addItem(it) }
        addPlus(plusLabel)
        right.forEach { addItem(it) }
        colour()
    }

    /** Changes one button's icon and name (the view button shows the view you're on). */
    fun update(id: String, icon: Int, label: String) {
        val (old, holder) = items.firstOrNull { it.first.id == id } ?: return
        val i = items.indexOfFirst { it.first.id == id }
        items[i] = Item(old.id, icon, label) to holder
        (holder.getChildAt(0) as ImageView).setImageResource(icon)
        (holder.getChildAt(1) as TextView).text = label
        describe(holder, label)
        colour()
    }

    private fun minHeight() = PlentyUi.dp(context, (if (PlentyTheme.bigTouch(context)) 64 else 58) - (if (PlentyUi.isShort(context)) 14 else 0))

    private fun addItem(item: Item) {
        val holder = LinearLayout(context).apply {
            orientation = VERTICAL
            gravity = Gravity.CENTER
            minimumHeight = minHeight()
            isClickable = true
            isFocusable = true
            val tv = android.util.TypedValue()
            context.theme.resolveAttribute(android.R.attr.selectableItemBackgroundBorderless, tv, true)
            background = context.getDrawable(tv.resourceId)
            setOnClickListener { v -> onClick?.invoke(item.id, v) }
        }
        val icon = ImageView(context).apply {
            setImageResource(item.icon)
            importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO
        }
        // the icon and the name each centred on their own (nothing beside either, so neither is pushed off centre)
        holder.addView(icon, LayoutParams(PlentyUi.dp(context, 24), PlentyUi.dp(context, 24)).apply { gravity = Gravity.CENTER_HORIZONTAL })
        val label = PlentyUi.text(context, item.label, 0.72f).apply {
            gravity = Gravity.CENTER
            maxLines = 1
            ellipsize = android.text.TextUtils.TruncateAt.END
            setPadding(0, PlentyUi.dp(context, 4), 0, 0)
            importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO
            if (PlentyUi.isShort(context)) visibility = GONE
        }
        holder.addView(label, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT).apply { gravity = Gravity.CENTER_HORIZONTAL })
        describe(holder, item.label)
        addView(holder, LayoutParams(0, LayoutParams.WRAP_CONTENT, 1f))
        items.add(item to holder)
    }

    private fun describe(holder: View, label: String) {
        holder.contentDescription = label
        ViewCompat.setAccessibilityDelegate(holder, object : AccessibilityDelegateCompat() {
            override fun onInitializeAccessibilityNodeInfo(host: View, info: AccessibilityNodeInfoCompat) {
                super.onInitializeAccessibilityNodeInfo(host, info)
                info.className = "android.widget.Button"
            }
        })
    }

    private fun addPlus(label: String) {
        val size = PlentyUi.dp(context, if (PlentyUi.isShort(context)) 48 else 56)
        val holder = FrameLayout(context).apply {
            clipChildren = false
            clipToPadding = false
            minimumHeight = minHeight()
        }
        val button = ImageView(context).apply {
            setImageResource(R.drawable.cal_ic_plus)
            scaleType = ImageView.ScaleType.CENTER
            contentDescription = label
            isClickable = true
            isFocusable = true
            setOnClickListener { v -> onClick?.invoke(PLUS, v) }
            ViewCompat.setAccessibilityDelegate(this, object : AccessibilityDelegateCompat() {
                override fun onInitializeAccessibilityNodeInfo(host: View, info: AccessibilityNodeInfoCompat) {
                    super.onInitializeAccessibilityNodeInfo(host, info)
                    info.className = "android.widget.Button"
                }
            })
        }
        // raised a little above the bar, like the Plenty + buttons elsewhere
        holder.addView(button, FrameLayout.LayoutParams(size, size, Gravity.CENTER).apply {
            topMargin = -PlentyUi.dp(context, if (PlentyUi.isShort(context)) 4 else 10)
        })
        plus = holder
        addView(holder, LayoutParams(0, LayoutParams.WRAP_CONTENT, 1f))
    }

    /** Paints the bar from Make it yours. Call again from onResume. */
    fun colour() {
        val bar = PlentyTheme.shownBarColor(context)
        val on = PlentyTheme.onColor(bar)
        background = PlentyUi.rounded(context, bar, 28, bottom = false)
        elevation = if (PlentyTheme.isSimple(context)) 0f else PlentyUi.dp(context, 8).toFloat()
        for ((_, holder) in items) {
            (holder.getChildAt(0) as ImageView).imageTintList = ColorStateList.valueOf(on)
            (holder.getChildAt(1) as TextView).apply {
                setTextColor(on)
                setTypeface(Typeface.create(typeface, if (PlentyTheme.bold(context)) Typeface.BOLD else Typeface.NORMAL))
                // names always show (a bar of buttons has no "open tab"); sideways, icons only, as on the tab bars
                visibility = if (PlentyUi.isShort(context)) GONE else VISIBLE
            }
        }
        val accent = PlentyTheme.buttonColor(context)
        (plus?.getChildAt(0) as? ImageView)?.apply {
            background = android.graphics.drawable.GradientDrawable().apply {
                shape = android.graphics.drawable.GradientDrawable.OVAL
                setColor(accent)
                // a ring in the page colour, so the button stands clear of the bar
                setStroke(PlentyUi.dp(context, 4), context.getProperBackgroundColor())
            }
            imageTintList = ColorStateList.valueOf(PlentyTheme.onColor(accent))
            elevation = if (PlentyTheme.isSimple(context)) 0f else PlentyUi.dp(context, 6).toFloat()
        }
    }

    companion object {
        const val PLUS = "plus"
    }
}

/**
 * The small menus the bar's buttons open: a rounded card, centred on the screen just above the bar, with a small
 * heading and a row per choice (an icon on a rounded tile, the name, sometimes a line under it, and a tick on the
 * one in use). Tap outside or Back to close.
 */
object CalendarMenu {
    class Row(val icon: Int, val label: String, val info: String? = null, val ticked: Boolean = false, val onPick: () -> Unit)

    fun show(a: Activity, title: String, rows: List<Row>, bar: View?): Dialog? {
        if (a.isFinishing || a.isDestroyed) return null
        val dialog = Dialog(a)
        val card = PlentyUi.cardColor(a)
        val text = a.getProperTextColor()
        val accent = PlentyTheme.readableAccent(a.getProperPrimaryColor(), card, PlentyTheme.highContrast(a))
        val dp = { v: Int -> PlentyUi.dp(a, v) }
        val list = LinearLayout(a).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(10), dp(8), dp(10), dp(10))
            val edge = if (PlentyTheme.highContrast(a) || PlentyTheme.isSimple(a)) PlentyTheme.mix(text, a.getProperBackgroundColor(), 0.6f) else 0
            background = PlentyUi.rounded(a, card, 24, stroke = edge)
        }
        list.addView(PlentyUi.text(a, title, 0.8f, accent, bold = true).apply {
            isAllCaps = true
            letterSpacing = 0.05f
            setPadding(dp(14), dp(8), dp(14), dp(6))
            ViewCompat.setAccessibilityHeading(this, true)
        })
        rows.forEach { r -> list.addView(row(a, r, accent, text) { dialog.dismiss(); r.onPick() }) }
        dialog.setContentView(ScrollView(a).apply { addView(list) })
        dialog.setCanceledOnTouchOutside(true)
        dialog.window?.apply {
            setBackgroundDrawable(ColorDrawable(Color.TRANSPARENT))
            // centred across the screen, just above the bar
            setGravity(Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL)
            val width = minOf(a.resources.displayMetrics.widthPixels - dp(32), dp(340))
            setLayout(width, WindowManager.LayoutParams.WRAP_CONTENT)
            attributes = attributes.apply { y = (bar?.height ?: 0) + dp(12) }
            setDimAmount(0.45f)
            addFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND)
        }
        dialog.show()
        return dialog
    }

    private fun row(a: Activity, r: Row, accent: Int, text: Int, onClick: () -> Unit): View {
        val dp = { v: Int -> PlentyUi.dp(a, v) }
        val row = LinearLayout(a).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = dp(if (PlentyTheme.bigTouch(a)) 60 else 54)
            setPadding(dp(10), dp(6), dp(10), dp(6))
            isClickable = true
            isFocusable = true
            background = if (r.ticked) PlentyUi.rounded(a, PlentyTheme.mix(accent, PlentyUi.cardColor(a), 0.86f), 16) else null
            val tv = android.util.TypedValue()
            a.theme.resolveAttribute(android.R.attr.selectableItemBackground, tv, true)
            foreground = a.getDrawable(tv.resourceId)
            contentDescription = listOfNotNull(r.label, r.info, if (r.ticked) a.getString(R.string.cs_picked) else null).joinToString(". ")
            setOnClickListener { onClick() }
        }
        val tile = FrameLayout(a).apply {
            background = PlentyUi.rounded(a, PlentyTheme.mix(accent, PlentyUi.cardColor(a), 0.84f), 11)
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            addView(ImageView(a).apply {
                setImageResource(r.icon)
                imageTintList = ColorStateList.valueOf(accent)
            }, FrameLayout.LayoutParams(dp(20), dp(20), Gravity.CENTER))
        }
        row.addView(tile, LinearLayout.LayoutParams(dp(38), dp(38)).apply { marginEnd = dp(14) })
        val words = LinearLayout(a).apply {
            orientation = LinearLayout.VERTICAL
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            addView(PlentyUi.text(a, r.label, 1f, text, bold = true))
            if (!r.info.isNullOrEmpty()) addView(PlentyUi.text(a, r.info, 0.8f, text).apply { alpha = 0.72f })
        }
        row.addView(words, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        if (r.ticked) row.addView(ImageView(a).apply {
            setImageResource(org.fossify.commons.R.drawable.ic_check_vector)
            imageTintList = ColorStateList.valueOf(accent)
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        })
        return row
    }
}
