package dev.rnkit

import android.content.Context
import android.view.Gravity
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.TextView
import androidx.recyclerview.widget.LinearLayoutManager
import androidx.recyclerview.widget.RecyclerView
import kotlin.math.roundToInt

/** Android scroll physics and recycling. Rust owns the data and stable IDs. */
class RnkitList(context: Context, private val token: Long, width: Int, height: Int, private val custom: Boolean) : RecyclerView(context) {
    // Keep RecyclerViewAccessibilityDelegate installed. It supplies the
    // collection dimensions and handles the TalkBack scroll actions.
    private var identifier: String? = null
    private var hint: String? = null

    fun metadata(testId: String, help: String) {
        identifier = testId.ifEmpty { null }
        hint = help.ifEmpty { null }
        if (isAttachedToWindow) sendAccessibilityEvent(android.view.accessibility.AccessibilityEvent.TYPE_WINDOW_CONTENT_CHANGED)
    }

    override fun onInitializeAccessibilityNodeInfo(info: android.view.accessibility.AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        identifier?.let { info.viewIdResourceName = it }
        hint?.let { info.tooltipText = it }
    }

    // A button in a row shows its press at once. Scrolling still cancels it.
    override fun shouldDelayChildPressedState() = false

    private external fun count(token: Long): Int
    private external fun key(token: Long, index: Int): Long
    private external fun height(token: Long, index: Int): Int
    private external fun text(token: Long, index: Int): String?
    private external fun absolute(
        token: Long, kind: Int, index: Int, offset: Long, delta: Int, first: Int, y: Int, density: Float
    ): Long

    private external fun bind(token: Long, index: Int, parent: FrameLayout): Long
    private external fun recycle(token: Long, slot: Long)

    // RecyclerView reports the last completed layout until the next frame.
    // More than one page or measurement can arrive during that interval.
    private var pendingPosition = NO_POSITION
    private var pendingTop = 0
    private var pendingEnd = false
    private val linear = object : LinearLayoutManager(context) {
        override fun onLayoutCompleted(state: RecyclerView.State) {
            super.onLayoutCompleted(state)
            pendingPosition = NO_POSITION
        }
    }

    private fun position(index: Int, top: Int, end: Boolean = false) {
        pendingPosition = index
        pendingTop = top
        pendingEnd = end
        linear.scrollToPositionWithOffset(index, top)
    }

    private val viewportWidth = dp(width)
    private val viewportHeight = dp(height)
    private fun dp(value: Int) = (value * resources.displayMetrics.density).roundToInt()

    private class Row(view: android.view.View) : ViewHolder(view) {
        var slot = 0L
    }
    private val resize = Any()
    private val rows = object : Adapter<Row>() {
        init { setHasStableIds(true) }
        override fun getItemCount() = count(token)
        override fun getItemId(position: Int) = key(token, position)
        override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): Row {
            val view = if (custom) FrameLayout(context) else TextView(context).apply {
                gravity = Gravity.CENTER_VERTICAL
                isSingleLine = true
            }
            view.layoutParams = LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT)
            return Row(view)
        }
        private fun release(holder: Row) {
            val slot = holder.slot
            holder.slot = 0L
            if (slot != 0L) recycle(token, slot)
        }
        override fun onViewRecycled(holder: Row) = release(holder)
        override fun onBindViewHolder(holder: Row, position: Int, payloads: MutableList<Any>) {
            if (payloads.isNotEmpty() && payloads.all { it === resize }) {
                holder.itemView.layoutParams.height = dp(height(token, position))
                holder.itemView.requestLayout()
            } else onBindViewHolder(holder, position)
        }
        override fun onBindViewHolder(holder: Row, position: Int) {
            val view = holder.itemView
            view.layoutParams.height = dp(height(token, position))
            if (view is FrameLayout) {
                release(holder)
                holder.slot = bind(token, position, view)
            } else (view as TextView).text = text(token, position)
        }
    }
    init {
        layoutManager = linear
        itemAnimator = null
        adapter = rows
    }

    override fun onMeasure(widthSpec: Int, heightSpec: Int) {
        fun exact(size: Int, spec: Int) = MeasureSpec.makeMeasureSpec(resolveSize(size, spec), MeasureSpec.EXACTLY)
        super.onMeasure(exact(viewportWidth, widthSpec), exact(viewportHeight, heightSpec))
    }

    fun change(kind: Int, index: Int, offset: Long, delta: Int, flag: Boolean) {
        val queued = pendingPosition != NO_POSITION
        val first = if (queued) pendingPosition else linear.findFirstVisibleItemPosition()
        val y = if (queued) pendingTop else linear.findViewByPosition(first)?.top ?: 0
        fun atEnd() = if (queued) pendingEnd else !canScrollVertically(1)
        fun toEnd() {
            val last = rows.itemCount - 1
            if (last >= 0) position(last, height - dp(height(token, last)), end = true)
        }
        when (kind) {
            1 -> {
                val end = flag && atEnd()
                rows.notifyItemRangeInserted(0, index)
                if (flag && first >= 0) position(first + index, y, end)
            }
            2 -> {
                // A local send can request the new end in the same update.
                val follow = delta == 1 || (flag && atEnd())
                rows.notifyItemRangeInserted(rows.itemCount - index, index)
                if (follow) toEnd()
            }
            3 -> {
                val keep = flag && delta != 0 && first >= index
                val end = keep && atEnd()
                rows.notifyItemChanged(index, if (delta == 0) null else resize)
                if (keep) position(first, maxOf(y, 1 - dp(height(token, first))), end)
            }
            4 -> if (flag) toEnd() else position(index, 0, index == rows.itemCount - 1)
            5 -> {
                val shift = flag && first >= index
                val end = shift && atEnd()
                rows.notifyItemRangeInserted(index, delta)
                if (shift) position(first + delta, y, end)
            }
            6 -> {
                val end = flag && atEnd()
                rows.notifyItemRemoved(index)
                when {
                    rows.itemCount == 0 -> pendingPosition = NO_POSITION
                    flag && first > index -> position(first - 1, y, end)
                    flag && first >= rows.itemCount -> toEnd()
                    flag && first == index -> position(index, 0, end)
                }
            }
            7 -> {
                // The second index is the destination after removing the row.
                // Anchor by position without rounding the user's pixel offset.
                val next = when {
                    first == index -> delta
                    index < first && first <= delta -> first - 1
                    delta <= first && first < index -> first + 1
                    else -> first
                }
                val end = next == rows.itemCount - 1 && atEnd()
                rows.notifyItemMoved(index, delta)
                if (flag && first in minOf(index, delta)..maxOf(index, delta)) position(next, y, end)
            }
            8 -> {
                pendingPosition = NO_POSITION
                rows.notifyDataSetChanged()
            }
        }
        // A fixed content offset can point into a different row after an
        // edit. RecyclerView otherwise keeps the old item at the same pixel.
        if (!flag && first >= 0 && when (kind) {
            1 -> true
            3 -> delta != 0 && first >= index
            5, 6 -> first >= index && rows.itemCount != 0
            7 -> first in minOf(index, delta)..maxOf(index, delta)
            else -> false
        }) {
            val anchor = absolute(token, kind, index, offset, delta, first, y, resources.displayMetrics.density)
            position((anchor ushr 32).toInt(), anchor.toInt())
        }
    }
}
