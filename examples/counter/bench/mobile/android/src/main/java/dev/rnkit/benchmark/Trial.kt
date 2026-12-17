package dev.rnkit.benchmark

import android.app.Activity
import android.content.pm.ApplicationInfo
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.os.Debug
import android.os.Handler
import android.os.HandlerThread
import android.os.Process
import android.os.SystemClock
import android.view.*
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.*
import com.facebook.react.ReactHost
import com.facebook.react.defaults.DefaultNewArchitectureEntryPoint
import com.facebook.react.defaults.DefaultReactHost
import com.facebook.react.interfaces.fabric.ReactSurface
import com.facebook.react.shell.MainReactPackage
import com.facebook.react.soloader.OpenSourceMergedSoMapping
import com.facebook.soloader.SoLoader
import dev.rnkit.NativeCounterHost
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import kotlin.math.roundToInt

private const val WARM = 20
private const val SAMPLES = 120
private const val TOTAL = WARM + SAMPLES

/** Deliver to the actual root of this activity. Never inject system-wide input. */
class Trial : Activity(), Choreographer.FrameCallback, ViewTreeObserver.OnPreDrawListener {
    private lateinit var root: FrameLayout
    private lateinit var mode: String
    private lateinit var feedback: String
    private lateinit var token: String
    private var nativeHost: NativeCounterHost? = null
    private var reactHost: ReactHost? = null
    private var surface: ReactSurface? = null
    private val metricsThread = HandlerThread("trial-frames")
    private val frames = ArrayList<LongArray>(1500)
    private val collector = Window.OnFrameMetricsAvailableListener { _, metrics, drops ->
        frames.add(longArrayOf(metrics.getMetric(FrameMetrics.INTENDED_VSYNC_TIMESTAMP),
            metrics.getMetric(FrameMetrics.TOTAL_DURATION), metrics.getMetric(FrameMetrics.DEADLINE),
            drops.toLong(), metrics.getMetric(FrameMetrics.LAYOUT_MEASURE_DURATION),
            metrics.getMetric(FrameMetrics.DRAW_DURATION), metrics.getMetric(FrameMetrics.GPU_DURATION),
            metrics.getMetric(FrameMetrics.COMMAND_ISSUE_DURATION)))
    }
    private val dispatch = LongArray(TOTAL)
    private val draw = LongArray(TOTAL)
    private val commit = LongArray(TOTAL)
    private val position = IntArray(2)
    private lateinit var values: List<TextView>
    private lateinit var plus: TextView
    private var sent = 0
    private var wait = 0
    private var down = 0L
    private var started = 0L
    private var ready = 0L
    private var cpu = 0L
    private var firstFrame = 0L
    private var lastFrame = 0L
    private var pulse: android.graphics.drawable.ColorDrawable? = null
    private var stage = false
    private var pending = false
    private var finished = false

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        check(applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE == 0)
        mode = requireNotNull(intent.getStringExtra("mode"))
        feedback = intent.getStringExtra("feedback") ?: "ripple"
        require(feedback in setOf("flat", "ripple", "steady"))
        token = intent.getStringExtra("token") ?: "manual"
        require(token.matches(Regex("[a-zA-Z0-9]{1,32}")))
        root = FrameLayout(this)
        setContentView(root)
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        started = System.nanoTime()
        when (mode) {
            "native" -> buildNative()
            "rnkit" -> nativeHost = NativeCounterHost(root, 0)
            "fabric" -> {
                SoLoader.init(applicationContext, OpenSourceMergedSoMapping)
                DefaultNewArchitectureEntryPoint.load()
                val host = DefaultReactHost.getDefaultReactHost(
                    context = applicationContext,
                    packageList = listOf(MainReactPackage()),
                    useDevSupport = false
                )
                reactHost = host
                val props = Bundle().apply { putString("feedback", feedback) }
                surface = host.createSurface(this, "InputComparison", props).also {
                    root.addView(requireNotNull(it.view))
                    it.start()
                }
            }
            else -> error("Unknown mode")
        }
        metricsThread.start()
        window.addOnFrameMetricsAvailableListener(collector, Handler(metricsThread.looper))
        root.viewTreeObserver.addOnPreDrawListener(this)
        root.postDelayed({ check(finished) { "Timeout in $mode, sent $sent, ready $ready, pending $pending" } }, 40000)
    }

    private fun dp(n: Int) = (n * resources.displayMetrics.density).roundToInt()

    private fun buildNative() {
        val column = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER
            val p = dp(4)
            setPadding(p, p, p, p)
        }
        root.addView(column, FrameLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT, Gravity.CENTER))
        repeat(3) { index ->
            val row = LinearLayout(this).apply { gravity = Gravity.CENTER }
            column.addView(row, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT).apply {
                if (index > 0) topMargin = dp(12)
            })
            var count = 0
            val label = TextView(this).apply {
                text = "0"
                gravity = Gravity.CENTER
                textSize = 17f
                minWidth = dp(36)
            }
            fun action(title: String, step: Int) = Button(this).apply {
                text = title
                isAllCaps = false
                minWidth = dp(48)
                minimumWidth = dp(48)
                minHeight = dp(48)
                minimumHeight = dp(48)
                if (index == 2) {
                    setTextColor(Color.WHITE)
                    background = GradientDrawable().apply {
                        cornerRadius = dp(14).toFloat()
                        setColor(Color.rgb(47, 85, 230))
                    }
                }
                setOnClickListener {
                    count += step
                    label.text = count.toString()
                }
            }
            row.addView(action("−", -1))
            row.addView(label, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT).apply {
                leftMargin = dp(12)
                rightMargin = dp(12)
            })
            row.addView(action("+", 1))
        }
    }

    private fun texts(v: View, output: MutableList<TextView>) {
        if (v is TextView) output.add(v)
        if (v is ViewGroup) for (i in 0 until v.childCount) texts(v.getChildAt(i), output)
    }

    override fun onPreDraw(): Boolean {
        if (ready == 0L) {
            val labels = mutableListOf<TextView>()
            texts(root, labels)
            val buttons = labels.filter { it.text.toString() == "+" }
            val numbers = labels.filter { it.text.toString() == "0" }
            if (buttons.size != 3 || numbers.size != 3 || buttons.any { it.width == 0 }) return true
            ready = System.nanoTime()
            values = numbers
            plus = buttons[1]
            check(root.isHardwareAccelerated)
            if (mode != "fabric") {
                // Make only the feedback on the exercised button comparable.
                // Preserve the installed native target and input callbacks.
                val button = plus as Button
                button.stateListAnimator = null
                button.elevation = 0f
                button.backgroundTintList = null
                val plain = android.graphics.drawable.ColorDrawable(Color.TRANSPARENT)
                button.background = if (feedback == "ripple") {
                    android.graphics.drawable.RippleDrawable(
                        android.content.res.ColorStateList.valueOf(0x32000000),
                        plain, android.graphics.drawable.ColorDrawable(Color.WHITE))
                } else plain
            }
            if (feedback == "steady") {
                // Diagnostic control. Change a single pixel every vsync to keep
                // the surface drawing while retaining flat button feedback.
                val dot = android.graphics.drawable.ColorDrawable(Color.WHITE)
                dot.setBounds(0, 0, 1, 1)
                root.overlay.add(dot)
                pulse = dot
            }
            root.postDelayed({ Choreographer.getInstance().postFrameCallback(this) }, 700)
        } else if (pending && values[1].text.toString() == sent.toString()) {
            val at = sent - 1
            draw[at] = System.nanoTime() - dispatch[at]
            pending = false
            check(values[0].text.toString() == "0" && values[2].text.toString() == "0")
            root.viewTreeObserver.registerFrameCommitCallback {
                commit[at] = System.nanoTime() - dispatch[at]
            }
        }
        return true
    }

    private fun touch(type: Int) {
        root.getLocationInWindow(position)
        val x = -position[0]
        val y = -position[1]
        plus.getLocationInWindow(position)
        val now = SystemClock.uptimeMillis()
        if (type == MotionEvent.ACTION_DOWN) down = now
        val event = MotionEvent.obtain(down, now, type, x + position[0] + plus.width / 2f,
            y + position[1] + plus.height / 2f, 0)
        event.source = InputDevice.SOURCE_TOUCHSCREEN
        if (type == MotionEvent.ACTION_UP) dispatch[sent - 1] = System.nanoTime()
        try {
            check(root.dispatchTouchEvent(event))
        } finally {
            event.recycle()
        }
    }

    override fun doFrame(frameTimeNanos: Long) {
        if (finished) return
        pulse?.let {
            stage = !stage
            it.color = if (stage) 0xfffefefe.toInt() else Color.WHITE
        }
        // A down/up pair across two VSYNCs followed by idle frames. No sleep
        // on the UI thread. Do not queue a tap behind a delayed state change.
        if (wait > 0) wait--
        else if (down != 0L) {
            sent++
            pending = true
            touch(MotionEvent.ACTION_UP)
            down = 0L
            wait = 3
        } else if (!pending && (sent == 0 || commit[sent - 1] != 0L)) {
            if (sent == TOTAL) {
                lastFrame = frameTimeNanos
                cpu = Process.getElapsedCpuTime() - cpu
                root.postDelayed(::record, 350)
                return
            }
            if (sent == WARM) {
                firstFrame = frameTimeNanos
                cpu = Process.getElapsedCpuTime()
            }
            touch(MotionEvent.ACTION_DOWN)
            wait = 1
        }
        Choreographer.getInstance().postFrameCallback(this)
    }

    private fun record() {
        check(draw.all { it > 0L } && commit.all { it > 0L })
        check(values.all { it.isAttachedToWindow })
        finished = true
        window.removeOnFrameMetricsAvailableListener(collector)
        val result = JSONObject()
            .put("platform", "android").put("mode", mode)
            .put("token", token).put("feedback", feedback)
            .put("sdk", android.os.Build.VERSION.SDK_INT)
            .put("model", android.os.Build.MODEL)
            .put("warmup", WARM).put("hz", display!!.refreshRate.toDouble())
            .put("cpuMs", cpu).put("elapsedNs", lastFrame - firstFrame)
            .put("readyNs", ready - started).put("pssKB", Debug.getPss())
            .put("drawNs", JSONArray(draw.drop(WARM)))
            .put("commitNs", JSONArray(commit.drop(WARM)))
        val out = File(getExternalFilesDir(null), "input.json")
        Handler(metricsThread.looper).post {
            val measured = frames.filter { it[0] in firstFrame until lastFrame }
            // Some emulator frames have no valid deadline. Preserve them
            // and report the uncertainty instead of losing a whole launch.
            check(measured.isNotEmpty())
            result.put("frameNs", JSONArray(measured.map { it[1] }))
            result.put("budgetNs", JSONArray(measured.map { it[2] }))
            result.put("droppedMetrics", measured.sumOf { it[3] })
            result.put("layoutNs", JSONArray(measured.map { it[4] }))
            result.put("drawWorkNs", JSONArray(measured.map { it[5] }))
            result.put("gpuNs", JSONArray(measured.map { it[6] }))
            result.put("commandsNs", JSONArray(measured.map { it[7] }))
            val tmp = File(out.parentFile, "input.tmp")
            tmp.writeText(result.toString())
            check(tmp.renameTo(out))
            android.util.Log.i("RNKitTrial", "done $mode $feedback $sent")
        }
    }

    override fun onResume() {
        super.onResume()
        reactHost?.onHostResume(this)
    }

    override fun onPause() {
        reactHost?.onHostPause(this)
        super.onPause()
    }

    override fun onDestroy() {
        finished = true
        Choreographer.getInstance().removeFrameCallback(this)
        root.viewTreeObserver.removeOnPreDrawListener(this)
        window.removeOnFrameMetricsAvailableListener(collector)
        metricsThread.quitSafely()
        surface?.stop()
        reactHost?.onHostDestroy(this)
        nativeHost?.dispose()
        super.onDestroy()
    }
}
