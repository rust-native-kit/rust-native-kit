package dev.rnkit

import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import java.util.function.Consumer
import android.view.MotionEvent
import android.view.View
import android.widget.FrameLayout
import java.util.function.BiFunction
import kotlin.math.min
import kotlin.math.roundToInt

/** A local measure boundary. No window metrics or second Rust layout pass. */
class RnkitBounds : BiFunction<View, String, View> {
    override fun apply(child: View, spec: String): View =
        Bounds(child, spec.split(" ").map { it.toInt() })

    private class Bounds(val child: View, spec: List<Int>) : FrameLayout(child.context), Consumer<String> {
        private fun px(value: Int) = (value * resources.displayMetrics.density).roundToInt()
        private val maxW = px(spec[0])
        private val maxH = px(spec[1])
        private val ratio = if (spec[3] > 0) spec[2].toFloat() / spec[3] else 0f
        private val designW = px(spec[4])
        private val designH = px(spec[5])
        private val passive = spec[6] != 0
        private val fixedW = spec[7] != 0
        private val fixedH = spec[8] != 0

        init {
            clipChildren = false
            if (passive) {
                importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
                descendantFocusability = FOCUS_BLOCK_DESCENDANTS
            }
            addView(child, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT))
        }

        private val path = Path()
        private var radii: FloatArray? = null
        private var shadow: Paint? = null
        private var clipContent = false

        override fun accept(value: String) {
            val parts = value.split(" ").map { it.toInt() }
            radii = FloatArray(8) { px(parts[it / 2]).toFloat() }
            clipContent = parts[8] != 0
            val density = resources.displayMetrics.density
            shadow = if (parts[4] == 0) null else Paint(Paint.ANTI_ALIAS_FLAG).apply {
                // The filled centre is clipped out, leaving only the shadow.
                color = android.graphics.Color.BLACK
                setShadowLayer((parts[5] * density / 2f).coerceAtLeast(0.01f),
                    parts[6] * density, parts[7] * density, parts[4])
            }
            updatePath()
            invalidate()
        }

        private fun updatePath() {
            val corners = radii ?: return
            path.reset()
            path.addRoundRect(RectF(0f, 0f, width.toFloat(), height.toFloat()), corners, Path.Direction.CW)
        }

        override fun onSizeChanged(w: Int, h: Int, oldW: Int, oldH: Int) {
            super.onSizeChanged(w, h, oldW, oldH)
            updatePath()
        }

        override fun dispatchDraw(canvas: Canvas) {
            shadow?.let {
                val state = canvas.save()
                if (android.os.Build.VERSION.SDK_INT >= 26) canvas.clipOutPath(path)
                else {
                    @Suppress("DEPRECATION")
                    canvas.clipPath(path, android.graphics.Region.Op.DIFFERENCE)
                }
                canvas.drawPath(path, it)
                canvas.restoreToCount(state)
            }
            if (clipContent) {
                val state = canvas.save()
                canvas.clipPath(path)
                super.dispatchDraw(canvas)
                canvas.restoreToCount(state)
            } else super.dispatchDraw(canvas)
        }

        override fun dispatchTouchEvent(event: MotionEvent) =
            !passive && super.dispatchTouchEvent(event)

        private fun exact(n: Int) = MeasureSpec.makeMeasureSpec(n, MeasureSpec.EXACTLY)
        private fun bound(spec: Int, limit: Int): Int {
            if (limit < 0) return spec
            val mode = MeasureSpec.getMode(spec)
            if (mode == MeasureSpec.UNSPECIFIED)
                return MeasureSpec.makeMeasureSpec(limit, MeasureSpec.AT_MOST)
            return MeasureSpec.makeMeasureSpec(min(limit, MeasureSpec.getSize(spec)), mode)
        }

        override fun onMeasure(widthSpec: Int, heightSpec: Int) {
            val ws = bound(widthSpec, maxW)
            val hs = bound(heightSpec, maxH)
            if (designW > 0 && designH > 0) {
                child.measure(exact(designW), exact(designH))
                setMeasuredDimension(resolveSize(designW, ws), resolveSize(designH, hs))
                return
            }
            if (ratio == 0f) {
                super.onMeasure(ws, hs)
                return
            }
            val boundedW = MeasureSpec.getMode(ws) != MeasureSpec.UNSPECIFIED
            val boundedH = MeasureSpec.getMode(hs) != MeasureSpec.UNSPECIFIED
            if (!boundedW && !boundedH) super.onMeasure(ws, hs)
            val width = if (boundedW) MeasureSpec.getSize(ws) else measuredWidth
            val height = MeasureSpec.getSize(hs)
            if (fixedH || (!fixedW && boundedH && (!boundedW || width > height * ratio)))
                super.onMeasure(exact((height * ratio).roundToInt()), exact(height))
            else super.onMeasure(exact(width), exact((width / ratio).roundToInt()))
        }

        override fun onLayout(changed: Boolean, left: Int, top: Int, right: Int, bottom: Int) {
            if (designW == 0 || designH == 0) {
                super.onLayout(changed, left, top, right, bottom)
                return
            }
            val x = (width - designW) / 2
            val y = (height - designH) / 2
            child.layout(x, y, x + designW, y + designH)
            val scale = min(width.toFloat() / designW, height.toFloat() / designH)
            child.scaleX = scale
            child.scaleY = scale
        }
    }
}
