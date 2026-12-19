package dev.rnkit

import android.content.Context
import android.view.View
import android.view.ViewGroup
import androidx.swiperefreshlayout.widget.SwipeRefreshLayout
import java.util.function.BiFunction
import java.util.function.Consumer

/**
 * The pull to load again of Android. The platform has no such gesture of its
 * own: its apps put this layout of AndroidX around what scrolls. Rust gives
 * the scroll view and what to run on a pull, and gets the layout around it.
 */
class RnkitRefresh : BiFunction<View, Runnable, View> {
    override fun apply(scroll: View, pulled: Runnable): View {
        val layout = Layout(scroll.context)
        val fill = ViewGroup.LayoutParams.MATCH_PARENT
        layout.addView(scroll, ViewGroup.LayoutParams(fill, fill))
        layout.setOnRefreshListener { pulled.run() }
        return layout
    }

    /** Rust says whether the content loads: the layout shows it, or ends it. */
    private class Layout(context: Context) : SwipeRefreshLayout(context), Consumer<Boolean> {
        override fun accept(on: Boolean) {
            isRefreshing = on
        }
    }
}
