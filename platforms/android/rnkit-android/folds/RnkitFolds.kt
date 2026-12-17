package dev.rnkit

import android.app.Activity
import android.app.Application
import android.content.Context
import android.content.ContextWrapper
import android.os.Bundle
import android.view.View
import android.widget.FrameLayout
import androidx.window.layout.FoldingFeature
import androidx.window.layout.WindowInfoTracker
import java.util.function.BiFunction
import java.util.function.Consumer
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch

/** Optional AndroidX integration. Only packaged by the folds feature. */
class RnkitFolds : BiFunction<FrameLayout, Consumer<IntArray>, Runnable> {
    override fun apply(root: FrameLayout, send: Consumer<IntArray>): Runnable {
        var context: Context = root.context
        while (context is ContextWrapper && context !is Activity) context = context.baseContext
        if (context !is Activity) return Runnable {}
        val watch = Watch(context, root, send)
        watch.install()
        return Runnable { watch.close() }
    }

    private class Watch(
        private val activity: Activity,
        private val root: FrameLayout,
        private val send: Consumer<IntArray>,
    ) : Application.ActivityLifecycleCallbacks, View.OnAttachStateChangeListener {
        private val tracker = WindowInfoTracker.getOrCreate(activity)
        private var job: Job? = null
        private var stopped = false
        private var closed = false
        private var last = IntArray(0)
        private var density = 0f
        private var folds: List<FoldingFeature> = emptyList()
        private val origin = IntArray(2)
        private val layout = View.OnLayoutChangeListener { _, _, _, _, _, _, _, _, _ ->
            if (folds.isNotEmpty()) publish()
        }

        fun install() {
            activity.application.registerActivityLifecycleCallbacks(this)
            root.addOnAttachStateChangeListener(this)
            root.addOnLayoutChangeListener(layout)
            start()
        }

        private fun start() {
            if (closed || stopped || job != null || !root.isAttachedToWindow) return
            job = CoroutineScope(Dispatchers.Main).launch {
                tracker.windowLayoutInfo(activity).collect { info ->
                    folds = info.displayFeatures.filterIsInstance<FoldingFeature>()
                    publish()
                }
            }
        }

        private fun publish() {
            if (closed || stopped || !root.isAttachedToWindow || !root.isLaidOut) return
            // FoldingFeature.bounds uses window pixels. The app may mount
            // under an inset content view or inside a smaller native region.
            root.getLocationInWindow(origin)
            val packed = IntArray(folds.size * 5)
            var n = 0
            for (feature in folds) {
                val b = feature.bounds
                val vertical = feature.orientation == FoldingFeature.Orientation.VERTICAL
                val left = maxOf(0, b.left - origin[0])
                val top = maxOf(0, b.top - origin[1])
                val right = minOf(root.width, b.right - origin[0])
                val bottom = minOf(root.height, b.bottom - origin[1])
                if (left > right || top > bottom) continue
                // A crease has zero thickness along one axis.
                if (if (vertical) top == bottom else left == right) continue
                var flags = if (vertical) 1 else 0
                if (feature.state == FoldingFeature.State.HALF_OPENED) flags = flags or 2
                if (feature.isSeparating) flags = flags or 4
                if (feature.occlusionType == FoldingFeature.OcclusionType.FULL) flags = flags or 8
                packed[n++] = left
                packed[n++] = top
                packed[n++] = right - left
                packed[n++] = bottom - top
                packed[n++] = flags
            }
            val output = if (n == packed.size) packed else packed.copyOf(n)
            val scale = root.resources.displayMetrics.density
            if (output.contentEquals(last) && (output.isEmpty() || scale == density)) return
            last = output
            density = scale
            send.accept(output)
        }

        private fun pause() {
            job?.cancel()
            job = null
            folds = emptyList()
        }

        fun close() {
            if (closed) return
            closed = true
            pause()
            activity.application.unregisterActivityLifecycleCallbacks(this)
            root.removeOnAttachStateChangeListener(this)
            root.removeOnLayoutChangeListener(layout)
        }

        override fun onViewAttachedToWindow(view: View) = start()
        override fun onViewDetachedFromWindow(view: View) = pause()
        override fun onActivityStarted(a: Activity) {
            if (a === activity) {
                stopped = false
                start()
            }
        }
        override fun onActivityStopped(a: Activity) {
            if (a === activity) {
                stopped = true
                pause()
            }
        }
        override fun onActivityDestroyed(a: Activity) {
            if (a === activity) close()
        }
        override fun onActivityCreated(a: Activity, state: Bundle?) {}
        override fun onActivityResumed(a: Activity) {}
        override fun onActivityPaused(a: Activity) {}
        override fun onActivitySaveInstanceState(a: Activity, state: Bundle) {}
    }
}
