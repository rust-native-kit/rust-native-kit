package dev.rnkit.benchmark

import android.app.Activity
import android.content.pm.ApplicationInfo
import android.os.*
import android.system.Os
import android.system.OsConstants
import android.view.*
import android.widget.*
import androidx.recyclerview.widget.LinearLayoutManager
import androidx.recyclerview.widget.RecyclerView
import dev.rnkit.NativeCounterHost
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import kotlin.math.abs
import kotlin.math.roundToInt

private const val FIRST = 1_000_000L
private const val COUNT = 100_000
private const val PAGE = 100
private const val WARM = 32
private const val SWEEP = 96
private const val EVERY = 8
private const val TOTAL = WARM + 2 * SWEEP

/**
 * Step through the same 100k-row history at the display cadence. The logical
 * position belongs to the message, so it is independent of the number of pages
 * added to the start of the adapter. Observe it before *every* draw.
 */
class History : Activity(), Choreographer.FrameCallback, ViewTreeObserver.OnPreDrawListener {
    private var host: NativeCounterHost? = null
    private lateinit var list: RecyclerView
    private lateinit var layout: LinearLayoutManager
    private lateinit var older: View
    private lateinit var engine: String
    private lateinit var token: String
    private var step = 0
    private var waiting = false
    private var expected = 0L
    private var started = 0L
    private var before = 0L
    private var bindings = 0
    private val tick = LongArray(TOTAL)
    private val ready = LongArray(TOTAL)
    private val update = LongArray(TOTAL)
    private val errors = LongArray(TOTAL)
    private val settled = LongArray(TOTAL)
    private val metricsThread = HandlerThread("RNKit history frames")
    private val frames = ArrayList<LongArray>(TOTAL + 64)
    private val metrics = Window.OnFrameMetricsAvailableListener { _, f, missed ->
        frames.add(longArrayOf(f.getMetric(FrameMetrics.VSYNC_TIMESTAMP),
            f.getMetric(FrameMetrics.TOTAL_DURATION), f.getMetric(FrameMetrics.DEADLINE),
            f.getMetric(FrameMetrics.LAYOUT_MEASURE_DURATION), f.getMetric(FrameMetrics.DRAW_DURATION),
            missed.toLong(), f.getMetric(FrameMetrics.GPU_DURATION),
            f.getMetric(FrameMetrics.COMMAND_ISSUE_DURATION), f.getMetric(FrameMetrics.SYNC_DURATION),
            f.getMetric(FrameMetrics.SWAP_BUFFERS_DURATION), f.getMetric(FrameMetrics.UNKNOWN_DELAY_DURATION),
            f.getMetric(FrameMetrics.INTENDED_VSYNC_TIMESTAMP)))
    }

    private fun dp(n: Int) = (n * resources.displayMetrics.density).roundToInt()

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        check(applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE == 0)
        token = requireNotNull(intent.getStringExtra("token"))
        require(token.matches(Regex("[a-zA-Z0-9]{1,32}")))
        engine = requireNotNull(intent.getStringExtra("mode"))
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        val root = FrameLayout(this)
        setContentView(root)
        when (engine) {
            "native" -> native(root)
            "rnkit" -> {
                host = NativeCounterHost(root, 0, 3)
                val stack = root.getChildAt(0) as LinearLayout
                list = stack.getChildAt(0) as RecyclerView
                older = (stack.getChildAt(1) as LinearLayout).getChildAt(0)
            }
            else -> error("Unknown history engine")
        }
        layout = list.layoutManager as LinearLayoutManager
        check(list.adapter!!.hasStableIds())
        metricsThread.start()
        window.addOnFrameMetricsAvailableListener(metrics, Handler(metricsThread.looper))
        list.post {
            layout.scrollToPositionWithOffset(COUNT / 2, -19)
            list.postDelayed({
                check(list.height == dp(192) && list.width == dp(300)) {
                    "History viewport ${list.width} x ${list.height}"
                }
                expected = (COUNT / 2).toLong() * dp(48) + 19
                check(position() == expected)
                list.viewTreeObserver.addOnPreDrawListener(this)
                Choreographer.getInstance().postFrameCallback(this)
            }, 350)
        }
    }

    private fun native(root: FrameLayout) {
        val data = ArrayDeque<Long>(COUNT)
        repeat(COUNT) { data.addLast(FIRST + it) }
        val adapter = object : RecyclerView.Adapter<RecyclerView.ViewHolder>() {
            init { setHasStableIds(true) }
            override fun getItemCount() = data.size
            override fun getItemId(position: Int) = data[position]
            override fun onCreateViewHolder(parent: ViewGroup, type: Int): RecyclerView.ViewHolder {
                val row = TextView(parent.context).apply {
                    gravity = Gravity.CENTER_VERTICAL
                    isSingleLine = true
                    layoutParams = RecyclerView.LayoutParams(-1, dp(48))
                }
                return object : RecyclerView.ViewHolder(row) {}
            }
            override fun onBindViewHolder(holder: RecyclerView.ViewHolder, position: Int) {
                (holder.itemView as TextView).text = "${data[position]} · 메시지"
            }
        }
        list = RecyclerView(this).apply {
            layoutManager = LinearLayoutManager(this@History)
            itemAnimator = null
            this.adapter = adapter
        }
        val stack = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; gravity = Gravity.CENTER }
        stack.addView(list, dp(300), dp(192))
        val controls = LinearLayout(this)
        for (label in listOf("Older", "Grow", "Edit", "New", "End")) {
            controls.addView(Button(this).apply { text = label; isAllCaps = false; minWidth = dp(48) },
                LinearLayout.LayoutParams(-2, dp(48)))
        }
        older = controls.getChildAt(0)
        older.setOnClickListener {
            val index = layout.findFirstVisibleItemPosition()
            val top = layout.findViewByPosition(index)!!.top
            repeat(PAGE) { data.addFirst(data.first() - 1L) }
            adapter.notifyItemRangeInserted(0, PAGE)
            layout.scrollToPositionWithOffset(index + PAGE, top)
        }
        stack.addView(controls)
        stack.addView(EditText(this).apply { hint = "메시지" }, dp(300), dp(48))
        stack.addView(TextView(this))
        root.addView(stack, FrameLayout.LayoutParams(-2, -2, Gravity.CENTER))
    }

    private fun position(): Long {
        val index = layout.findFirstVisibleItemPosition()
        val row = layout.findViewByPosition(index) as TextView
        val id = list.getChildViewHolder(row).itemId
        check(row.height == dp(48))
        if (row.text.toString() != "$id · 메시지" || id != list.adapter!!.getItemId(index)) bindings++
        return (id - FIRST) * row.height - row.top
    }

    override fun doFrame(frameTimeNanos: Long) {
        check(!waiting)
        if (step > 0) settled[step - 1] = position() - expected
        if (step == TOTAL) {
            val cpu = Process.getElapsedCpuTime() - started
            list.viewTreeObserver.removeOnPreDrawListener(this)
            list.postDelayed({ save(cpu, frameTimeNanos) }, 350)
            return
        }
        if (step == WARM) started = Process.getElapsedCpuTime()
        waiting = true
        tick[step] = frameTimeNanos
        val direction = if (step < WARM + SWEEP) 1 else -1
        val dy = direction * (dp(48) / 3)
        expected += dy
        before = System.nanoTime()
        list.scrollBy(0, dy)
        if (step % EVERY == 0) check(older.callOnClick())
        update[step] = System.nanoTime() - before
    }

    override fun onPreDraw(): Boolean {
        if (waiting) {
            ready[step] = System.nanoTime() - before
            errors[step] = position() - expected
            check(list.adapter!!.itemCount == COUNT + (1 + step / EVERY) * PAGE)
            step++
            waiting = false
            Choreographer.getInstance().postFrameCallback(this)
        }
        return true
    }

    private fun save(cpu: Long, end: Long) {
        window.removeOnFrameMetricsAvailableListener(metrics)
        val result = JSONObject()
            .put("token", token).put("platform", "android").put("mode", engine)
            .put("sdk", Build.VERSION.SDK_INT).put("model", Build.MODEL)
            .put("pageBytes", Os.sysconf(OsConstants._SC_PAGESIZE))
            .put("hz", display!!.refreshRate.toDouble()).put("warmup", WARM)
            .put("row", dp(48)).put("width", list.width).put("height", list.height)
            .put("count", list.adapter!!.itemCount).put("page", PAGE).put("every", EVERY)
            .put("cpuMs", cpu).put("elapsedNs", end - tick[WARM])
            .put("pssKB", Debug.getPss()).put("bindingErrors", bindings)
            .put("warmMaxError", (errors.take(WARM) + settled.take(WARM)).maxOf { abs(it) })
            .put("errors", JSONArray(errors.drop(WARM)))
            .put("settled", JSONArray(settled.drop(WARM)))
            .put("tickNs", JSONArray(tick.drop(WARM).map { it - tick[WARM] }))
            .put("readyNs", JSONArray(ready.drop(WARM)))
            .put("updateNs", JSONArray(update.drop(WARM)))
        val out = File(getExternalFilesDir(null), "history.json")
        Handler(metricsThread.looper).post {
            val samples = JSONArray()
            for (f in frames) if (f[0] in tick[WARM] until end) {
                f[0] -= tick[WARM]
            f[11] -= tick[WARM]
                samples.put(JSONArray(f.toList()))
            }
            result.put("frames", samples)
            val tmp = File(out.parentFile, "history.tmp")
            tmp.writeText(result.toString())
            check(tmp.renameTo(out))
            android.util.Log.i("RNKitHistory", "done $engine $step")
        }
    }

    override fun onDestroy() {
        Choreographer.getInstance().removeFrameCallback(this)
        if (::list.isInitialized && list.viewTreeObserver.isAlive) {
            list.viewTreeObserver.removeOnPreDrawListener(this)
        }
        window.removeOnFrameMetricsAvailableListener(metrics)
        metricsThread.quitSafely()
        host?.dispose()
        super.onDestroy()
    }
}
