package dev.rnkit

import android.app.Activity
import android.os.Bundle
import android.widget.FrameLayout

/** One connection between an Activity and the Rust screen. */
interface Host {
    /** Lets go of the views and returns the token that a new Activity continues with. */
    fun detach(): Long
    fun dispose()
}

class CounterHost(root: FrameLayout, private val packed: Boolean, previous: Long, screen: Int = 0) : AndroidViews(root), Host {
    companion object { init { System.loadLibrary("counter_native") } }

    override fun bottomSheet(context: android.content.Context, canClose: Boolean, maxWidth: Int) =
        CounterSheets.sheet(context, canClose, maxWidth)
    override fun dragHandle(context: android.content.Context) = CounterSheets.handle(context)

    private external fun open(previous: Long, packed: Boolean, screen: Int): Long
    private external fun edit(key: Long, id: Long, text: String?, packed: Boolean): Boolean
    private external fun press(key: Long, id: Long, packed: Boolean): Boolean
    private external fun adjust(key: Long, id: Long, value: Int, packed: Boolean)
    private external fun changePress(key: Long, id: Long, code: Int, packed: Boolean)
    private external fun report(key: Long, id: Long, offset: Int, maximum: Int, packed: Boolean)
    private external fun close(key: Long)

    private var key = open(previous, packed, screen).also { check(it != 0L) }

    override fun edited(id: Long, value: String?) {
        if (key != 0L) edit(key, id, value, packed)
    }

    override fun adjusted(id: Long, value: Int) {
        if (key != 0L) adjust(key, id, value, packed)
    }

    override fun interaction(id: Long, code: Int) {
        if (key != 0L) changePress(key, id, code, packed)
    }

    override fun scrolled(id: Long, offset: Int, maximum: Int) {
        if (key != 0L) report(key, id, offset, maximum, packed)
    }

    override fun clicked(id: Long) {
        if (key != 0L) press(key, id, packed)
    }

    override fun detach(): Long {
        val token = key
        if (token != 0L) saveScrollPositions { id, offset -> report(token, id, offset, -1, packed) }
        key = 0L
        disconnect()
        return token
    }

    override fun dispose() {
        val token = detach()
        if (token != 0L) close(token)
    }
}

class CounterActivity : Activity() {
    private lateinit var host: Host

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = FrameLayout(this)
        setContentView(root)
        val previous = lastNonConfigurationInstance as? Long ?: 0L
        // "rust": Rust creates the views. Otherwise Kotlin does, from direct or packed commands.
        // "switches" is the screen with a view class that the kit does not have.
        val screen = when (intent.getStringExtra("screen")) {
            "switches" -> 1
            "fields" -> 2
            "history" -> 3
            "cards" -> 4
            "photos" -> 5
            "layers" -> 7
            "scroll" -> 8
            "grid" -> 10
            "gallery" -> 11
            "levels" -> 12
            "notes" -> 13
            "shares" -> 14
            "dialogs" -> 15
            "ink" -> 16
            "orbit" -> 17
            "chapters" -> 18
            "tints" -> 19
            "adaptive" -> 20
            "regions" -> 21
            "motion" -> 22
            "dock" -> 23
            "reveal" -> 24
            "focus" -> 25
            "profile" -> 26
            "covers" -> 27
            "swatches" -> 28
            "spacing" -> 29
            "work" -> 30
            "reading" -> 31
            "lookup" -> 32
            "inbox" -> 33
            "press" -> 9
            else -> 0
        }
        if (screen >= 2) {
            if (android.os.Build.VERSION.SDK_INT >= 30) {
                // The host owns the window. Keep the editor and its actions in
                // the visible region as the IME changes the bottom inset.
                window.setDecorFitsSystemWindows(false)
                root.setOnApplyWindowInsetsListener { view, insets ->
                    val area = insets.getInsets(android.view.WindowInsets.Type.systemBars() or
                        android.view.WindowInsets.Type.ime() or android.view.WindowInsets.Type.displayCutout())
                    view.setPadding(area.left, area.top, area.right, area.bottom)
                    insets
                }
                root.requestApplyInsets()
            } else {
                window.setSoftInputMode(android.view.WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE)
            }
        }
        val rust = when (screen) {
            in 3..6, 11, 16, 17, 18, 20, 22, 23, 24, 30, 32, 33 -> true
            else -> intent.getStringExtra("mode") == "rust"
        }
        host = if (rust) NativeCounterHost(root, previous, screen)
        else CounterHost(root, intent.getBooleanExtra("packed", false), previous, screen)
    }

    @Suppress("DEPRECATION")
    @Deprecated("Legacy back dispatch for Android 12 and lower")
    override fun onBackPressed() {
        if ((host as? NativeCounterHost)?.onBack() != true) super.onBackPressed()
    }

    override fun onRetainNonConfigurationInstance(): Any = host.detach()

    override fun onDestroy() {
        host.dispose()
        super.onDestroy()
    }
}
