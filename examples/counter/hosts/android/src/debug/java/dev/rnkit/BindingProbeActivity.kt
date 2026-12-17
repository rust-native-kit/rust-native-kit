package dev.rnkit

import android.app.Activity
import android.os.Build
import android.os.Bundle
import android.util.Log
import android.view.View
import android.view.ViewGroup
import android.widget.BaseAdapter
import android.widget.Checkable
import android.widget.Filterable
import android.widget.FrameLayout
import android.widget.ListView
import android.widget.TextView
import androidx.core.graphics.ColorUtils
import androidx.core.text.BidiFormatter
import com.google.android.material.button.MaterialButton
import com.google.android.material.color.MaterialColors
import com.google.android.material.slider.Slider

/** Compares what the generated Rust bindings report with the same calls in Kotlin. */
class BindingProbeActivity : Activity() {
    private external fun run(): String

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        System.loadLibrary("counter_native")
        LibraryAbi.verify(this)
        setContentView(FrameLayout(this))
        val content = findViewById<ViewGroup>(android.R.id.content)
        val before = content.childCount
        val report = run().lines().associate { it.substringBefore('=') to it.substringAfter('=') }
        report.forEach { (key, value) -> Log.i("RnkitBinding", "$key=$value") }

        check(report["api"] == Build.VERSION.SDK_INT.toString())
        val minor = if (Build.VERSION.SDK_INT >= 36) Build.getMinorSdkVersion(Build.VERSION.SDK_INT_FULL) else 0
        check(report["minor"] == minor.toString())
        val hasVariation = Build.VERSION.SDK_INT > 36 || (Build.VERSION.SDK_INT == 36 && minor >= 1)
        check(report["variation"] == if (hasVariation) "'wght' 550" else null)
        val mixed = ColorUtils.blendARGB(0xff3366cc.toInt(), 0xffcc9933.toInt(), 0.25f)
        val accent = MaterialColors.getColorRoles(mixed, true).accent
        check(report["libraries"] == "$mixed,$accent")
        val bidi = BidiFormatter.getInstance(false)
        check(report["bidi"] == listOf(bidi.isRtl("שלום"), bidi.isRtl("안녕하세요")).joinToString(","))
        val button = MaterialButton(this).apply {
            text = "다시 읽기"
            cornerRadius = 19
            isCheckable = true
            isChecked = true
        }
        check(report["material"] == listOf(button.text, button.cornerRadius, button.isChecked, 1).joinToString(","))
        check(report["pool"] == "1,true")
        val slider = Slider(this)
        val listener = window.decorView.tag as Slider.OnChangeListener
        window.decorView.tag = null
        slider.addOnChangeListener(listener)
        slider.value = 0.5f
        check(slider.id == 420)
        slider.removeOnChangeListener(listener)
        // An erased Java caller can pass an object of the wrong type. The
        // generated dispatcher must reject it before borrowing a Rust Slider.
        val bridge = Slider.OnChangeListener::class.java.getMethod("onValueChange",
            Any::class.java, java.lang.Float.TYPE, java.lang.Boolean.TYPE)
        val rejected = runCatching { bridge.invoke(listener, Any(), 0.5f, false) }.exceptionOrNull()
        check(rejected?.cause is UnsupportedOperationException)
        Log.i("RnkitBinding", "SLIDER")
        check(report["package"] == packageName)
        if (Build.VERSION.SDK_INT >= 30) {
            val metrics = windowManager.currentWindowMetrics
            check(report["bounds"] == "${metrics.bounds.width()}x${metrics.bounds.height()}")
            if (Build.VERSION.SDK_INT >= 34) check(report.getValue("density").toFloat() == metrics.density)
        } else {
            @Suppress("DEPRECATION")
            with(windowManager.defaultDisplay) {
                check(report["bounds"] == "${width}x${height}")
            }
        }
        check(report["rect"] == android.graphics.Rect(10, 2, 30, 40).toString())
        check(report["thrown"] == "android.content.res.Resources\$NotFoundException")
        // Java called Rust: two clicks, one long press, a sort through a closure and its reverse.
        check(report["clicks"] == "2")
        check(report["long"] == "1")
        check(report["sorted"] == "[3, 2, 1][1, 2, 3]")

        // Rust extended classes of the platform. Android loaded each one from memory.
        val gauge = content.getChildAt(before + 1)
        check(gauge.javaClass.name.startsWith("dev.rnkit.extend.View_Gauge_"))
        check(gauge.javaClass.name == report["class"] && gauge.javaClass.superclass == View::class.java)
        check(report["gauge"] == "120x80" && report["drawn"] == "1" && report["pixel"] == "ff2f55e6")
        check(report["squares"] == "[0, 1, 4, 9]")
        check(report["loud"] == "ABC3")
        check(report["seeded"] == "42:12345678")
        check(report["closed"] == "java.io.IOException")
        check(report["dropped"] == "1")

        // A class of Rust has interfaces of its own: the list checks the rows through
        // `Checkable`, and the adapter is `Filterable`.
        val list = content.getChildAt(before + 2) as ListView
        val adapter = list.adapter
        check(adapter is Filterable && adapter.javaClass.superclass == BaseAdapter::class.java)
        check(adapter.javaClass.interfaces.toList() == listOf(Filterable::class.java))
        check(report["rows"] == "0100" && report["rows_after"] == "0001" && report["made"] == "4")
        val row = list.getChildAt(3)
        check(row is Checkable && row is TextView && row.isChecked && row.text.toString() == "Sena")
        check(report["filter"]!!.startsWith("dev.rnkit.extend.Filter_Matcher_"))
        // A default method of an interface counts as a body. A method without one is refused.
        check(report["countdown"] == "3,2,1" && report["refused"] == "true")
        // Below Context, where Android hides methods: only a body of the public API is asked for.
        check(report["service"] == "true")

        // The view that Rust created is a real child with the state Rust gave it.
        check(content.childCount == before + 3)
        val added = content.getChildAt(before) as TextView
        check(added.text.toString() == "애랑 🎉" && report["text"] == "애랑 🎉")
        check(added.paddingLeft == 4 && added.paddingBottom == 16)
        check(added.visibility == View.VISIBLE)
        Log.i("RnkitBinding", "PASS")
    }
}
