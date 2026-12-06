package org.plentysoftware.calendar

import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import org.plentysoftware.ui.PlentyUi

/** Small look fixes for Fossify's own screens, so they read like the rest of the family. */
object CalendarLook {
    /**
     * Every text box under [root] gets hint words that read at 4.5:1 (WCAG 2.2 AA) on [behind] (the page colour):
     * Fossify's fade them to half, which was hard to read. Call after the screen's text colours are set.
     */
    fun readableHints(root: View, behind: Int) {
        when (root) {
            is EditText -> PlentyUi.readableHint(root, behind)
            is ViewGroup -> for (i in 0 until root.childCount) readableHints(root.getChildAt(i), behind)
        }
    }
}
