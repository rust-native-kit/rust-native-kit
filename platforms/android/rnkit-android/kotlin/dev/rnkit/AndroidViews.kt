package dev.rnkit

import android.text.Editable
import android.text.SpanWatcher
import android.text.Spannable
import android.text.Spanned
import android.text.TextWatcher
import android.view.KeyEvent
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.BaseInputConnection
import android.view.inputmethod.InputMethodManager
import android.widget.EditText
import android.content.Context
import android.content.res.ColorStateList
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.graphics.drawable.RippleDrawable
import android.util.LongSparseArray
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.Button
import android.widget.ScrollView
import android.widget.HorizontalScrollView
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView
import android.widget.ProgressBar
import android.widget.Switch
import android.widget.SeekBar
import java.nio.ByteBuffer
import java.nio.ByteOrder
import kotlin.math.roundToInt

/** Only this UI-thread object references Activity views. */
abstract class AndroidViews(private val root: FrameLayout) {
    private class Fill : GradientDrawable() { var gradient = false }
    private class StyledButton(context: Context) : Button(context) {
        var notify: ((Int) -> Unit)? = null
        private var previous = 0
        private val original = background
        private val tint = backgroundTintList
        private val colors = textColors
        private val insets = intArrayOf(paddingStart, paddingTop, paddingEnd, paddingBottom)
        fun restorePadding() = setPaddingRelative(insets[0], insets[1], insets[2], insets[3])
        fun restoreDefaults(fill: Int, ink: Int) {
            if (ink == 0 && textColors !== colors) setTextColor(colors)
            if (fill == 0 && background !== original) {
                background = original
                backgroundTintList = tint
                restorePadding()
            }
        }
        override fun drawableStateChanged() {
            super.drawableStateChanged()
            val send = notify ?: return
            val state = (if (isPressed) 1 else 0) or (if (isHovered) 2 else 0) or (if (isFocused) 4 else 0)
            val changed = previous xor state
            previous = state
            if (changed and 1 != 0) send(if (isPressed) 1 else 2)
            if (changed and 2 != 0) send(if (isHovered) 3 else 4)
            if (changed and 4 != 0) send(if (isFocused) 5 else 6)
        }
    }
    private class ActionSurface(context: Context) : FrameLayout(context) {
        var notify: ((Int) -> Unit)? = null
        private var previous = 0
        init {
            isClickable = true
            isFocusable = true
            descendantFocusability = FOCUS_BLOCK_DESCENDANTS
        }
        override fun getAccessibilityClassName(): CharSequence = "android.widget.Button"
        override fun drawableStateChanged() {
            super.drawableStateChanged()
            val send = notify ?: return
            val state = (if (isPressed) 1 else 0) or (if (isHovered) 2 else 0) or (if (isFocused) 4 else 0)
            val changed = previous xor state
            previous = state
            if (changed and 1 != 0) send(if (isPressed) 1 else 2)
            if (changed and 2 != 0) send(if (isHovered) 3 else 4)
            if (changed and 4 != 0) send(if (isFocused) 5 else 6)
        }
        fun disconnect() {
            notify = null
            setOnClickListener(null)
        }
    }
    protected open fun adjusted(id: Long, value: Int) {}
    private var writingLevel: View? = null
    fun contentLayout(id: Long, edges: Long, settings: Int) {
        val alignment = settings and 127
        val view = checkNotNull(controls[id])
        fun edge(shift: Int) = dp((edges ushr shift).toInt() and 65535)
        view.setPaddingRelative(edge(0), edge(16), edge(32), edge(48))
        if (view is Stack) {
            val gap = dp(settings ushr 8)
            if (gap != view.gap) {
                view.gap = gap
                for (index in 1 until view.childCount) {
                    val child = view.getChildAt(index)
                    val params = child.layoutParams as LinearLayout.LayoutParams
                    if (view.orientation == LinearLayout.VERTICAL) params.topMargin = gap
                    else params.marginStart = gap
                    child.layoutParams = params
                }
            }
            view.gravity = if (view.orientation == LinearLayout.VERTICAL) {
                when (alignment) {
                    1 -> Gravity.START or Gravity.CENTER_VERTICAL
                    3 -> Gravity.END or Gravity.CENTER_VERTICAL
                    else -> Gravity.CENTER
                }
            } else {
                when (alignment) {
                    1 -> Gravity.TOP or Gravity.CENTER_HORIZONTAL
                    3 -> Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL
                    else -> Gravity.CENTER
                }
            }
        }
    }

    fun decorate(id: Long, colors: Long, edge: Long, options: Long) {
        val view = checkNotNull(controls[id])
        val direction = (options and 255).toInt()
        // setColor can leave the previous shader attached to the Paint.
        val drawable = (view.background as? Fill)?.takeUnless { it.gradient && direction == 0 }
            ?: Fill().also { view.background = it }
        drawable.gradient = direction != 0
        if (direction == 0) drawable.setColor(colors.toInt())
        else {
            drawable.orientation = when (direction) {
                2 -> GradientDrawable.Orientation.LEFT_RIGHT
                3 -> GradientDrawable.Orientation.TL_BR
                4 -> GradientDrawable.Orientation.BL_TR
                else -> GradientDrawable.Orientation.TOP_BOTTOM
            }
            drawable.colors = intArrayOf(colors.toInt(), (colors ushr 32).toInt())
        }
        drawable.cornerRadius = dp((edge ushr 48).toInt()).toFloat()
        drawable.setStroke(dp((edge ushr 32).toInt() and 65535), edge.toInt())
        view.elevation = dp((options ushr 8).toInt() and 65535).toFloat()
    }

    fun typography(id: Long, word: Long) {
        val text = controls[id] as TextView
        val weight = (word ushr 16).toInt() and 65535
        val lines = (word ushr 32).toInt() and 65535
        val flags = (word ushr 48).toInt()
        text.textSize = (word and 65535).toFloat()
        if (android.os.Build.VERSION.SDK_INT >= 28) {
            text.typeface = Typeface.create(Typeface.DEFAULT, weight, false)
        } else {
            text.setTypeface(Typeface.DEFAULT, if (weight >= 600) Typeface.BOLD else Typeface.NORMAL)
        }
        text.gravity = Gravity.CENTER_VERTICAL or when (flags and 3) {
            1 -> Gravity.START
            3 -> Gravity.END
            else -> Gravity.CENTER_HORIZONTAL
        }
        text.maxLines = if (lines == 0) Int.MAX_VALUE else lines
        text.ellipsize = if (flags and 4 != 0) android.text.TextUtils.TruncateAt.END else null
    }

    fun fieldCommand(id: Long, action: Int) {
        val field = controls[id] as Editor
        if (action == 4) {
            field.enableSubmit { clicked(id) }
            return
        }
        val keyboard = field.context.getSystemService(Context.INPUT_METHOD_SERVICE) as? InputMethodManager
        if (action == 2) {
            if (field.isFocused) {
                keyboard?.hideSoftInputFromWindow(field.windowToken, 0)
                field.clearFocus()
            }
        } else if (field.requestFocus()) {
            if (action == 3 && BaseInputConnection.getComposingSpanStart(field.text) < 0)
                field.selectAll()
            keyboard?.showSoftInput(field, 0)
        }
    }

    fun setLevel(id: Long, n: Int) {
        val view = checkNotNull(controls[id])
        val previous = writingLevel
        writingLevel = view
        try {
            when (view) {
                is Switch -> view.isChecked = n != 0
                is ProgressBar -> view.progress = n
            }
        } finally { writingLevel = previous }
    }
    protected open fun interaction(id: Long, code: Int) {}
    private class Stack(context: Context, var gap: Int) : LinearLayout(context)
    private val controls = LongSparseArray<View>()
    private class Spoken : View.AccessibilityDelegate() {
        var name: String? = null
        var help: String? = null
        var identifier: String? = null
        override fun onInitializeAccessibilityNodeInfo(
            host: View, info: android.view.accessibility.AccessibilityNodeInfo
        ) {
            super.onInitializeAccessibilityNodeInfo(host, info)
            if (host is EditText) name?.takeIf { it.isNotEmpty() }?.let { info.hintText = it }
            help?.takeIf { it.isNotEmpty() }?.let { info.tooltipText = it }
            identifier?.let { info.viewIdResourceName = it }
        }
    }
    private val speech = LongSparseArray<Spoken>()
    fun accessibility(id: Long, flags: Int, label: String?, hint: String?, identifier: String?) {
        val view = checkNotNull(controls[id])
        if ((flags ushr 3) > 0) view.isAccessibilityHeading = true
        if (view !is EditText && label != null) view.contentDescription = label
        if (hint == null && identifier == null && !(view is EditText && label != null)) return
        val current = speech[id]
        val delegate = current ?: Spoken()
        delegate.name = label
        delegate.help = hint
        delegate.identifier = identifier
        if (current == null) {
            speech.put(id, delegate)
            view.accessibilityDelegate = delegate
        } else if (view.isAttachedToWindow) {
            view.sendAccessibilityEvent(android.view.accessibility.AccessibilityEvent.TYPE_WINDOW_CONTENT_CHANGED)
        }
    }

    /** A host with Material can supply a BottomSheetDialog without making
     * that dependency mandatory for all applications. */
    protected open fun bottomSheet(context: Context, canClose: Boolean, maxWidth: Int): android.app.Dialog? = null
    protected open fun dragHandle(context: Context): View? = null

    private class Destination(val dialog: android.app.Dialog, val title: TextView)
    private val dialogs = LongSparseArray<Destination>()
    fun showPresentation(id: Long) { checkNotNull(dialogs[id]).dialog.show() }
    private fun releaseDialog(id: Long) {
        val dialog = dialogs[id]?.dialog ?: return
        dialogs.remove(id)
        dialog.setOnCancelListener(null)
        dialog.dismiss()
    }

    private fun destination(id: Long, spec: Int): FrameLayout {
        val canClose = spec and 4 != 0
        val bottom = spec and 3 != 1
        val sheet = if (bottom) bottomSheet(context, canClose, dp(560)) else null
        val dialog = sheet ?: android.app.Dialog(context).apply {
            requestWindowFeature(android.view.Window.FEATURE_NO_TITLE)
            if (bottom) window?.setGravity(Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL)
        }
        dialog.setCancelable(canClose)
        dialog.setCanceledOnTouchOutside(canClose)
        val themed = dialog.context
        val grip = if (sheet != null && canClose) dragHandle(themed) else null
        val heading = TextView(themed).apply {
            textSize = 20f
            setTypeface(null, android.graphics.Typeface.BOLD)
            gravity = Gravity.CENTER
            setPadding(0, 0, 0, dp(16))
            visibility = View.GONE
            if (android.os.Build.VERSION.SDK_INT >= 28) isAccessibilityHeading = true
        }
        val frame = FrameLayout(themed)
        dialog.setContentView(LinearLayout(themed).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            val p = dp(24)
            setPadding(p, if (grip != null) 0 else p, p, p)
            minimumWidth = dp(288)
            if (grip != null) addView(grip)
            addView(heading)
            addView(frame)
        })
        if (bottom && sheet == null) {
            val width = minOf(dp(560), context.resources.displayMetrics.widthPixels)
            dialog.window?.setLayout(width, ViewGroup.LayoutParams.WRAP_CONTENT)
        }
        dialog.setOnCancelListener { clicked(id) }
        dialogs.put(id, Destination(dialog,heading))
        return frame
    }
    private val context get() = root.context
    private fun dp(value: Int) = (value * context.resources.displayMetrics.density).roundToInt()

    protected open fun scrolled(id: Long, offset: Int, maximum: Int) {}
    protected fun saveScrollPositions(save: (Long, Int) -> Unit) {
        val density = context.resources.displayMetrics.density
        for (i in 0 until controls.size()) {
            val view = controls.valueAt(i)
            if (view is ScrollView || view is HorizontalScrollView) {
                val position = if (view is ScrollView) view.scrollY else view.scrollX
                save(controls.keyAt(i), (position / density).roundToInt().coerceAtLeast(0))
            }
        }
    }
    fun jump(id: Long, target: Long) {
        val view = checkNotNull(controls[id])
        val value = if (target < 0) Int.MAX_VALUE / 2 else
            (target * context.resources.displayMetrics.density).roundToInt().coerceAtMost(Int.MAX_VALUE/2)
        fun move() {
            if (controls[id] !== view) return
            if (view is HorizontalScrollView) view.scrollTo(value, 0) else view.scrollTo(0, value)
        }
        if (view.isLaidOut && !view.isLayoutRequested) move()
        else view.addOnLayoutChangeListener(object: View.OnLayoutChangeListener {
            override fun onLayoutChange(v: View,l:Int,t:Int,r:Int,b:Int,ol:Int,ot:Int,or:Int,ob:Int) {
                v.removeOnLayoutChangeListener(this)
                move()
            }
        })
    }

    protected abstract fun clicked(id: Long)
    protected open fun edited(id: Long, value: String?) {}

    private class Editor(context: Context, multiline: Boolean, private val send: (String?) -> Unit) : EditText(context) {
        private var writing = false
        private var composing = false
        private var queued = false
        private val finish = Runnable {
            queued = false
            if (composing) report()
        }
        private val spans = object : SpanWatcher {
            override fun onSpanAdded(s: Spannable, what: Any, start: Int, end: Int) {
                if (!writing && !composing) marked()
            }
            override fun onSpanRemoved(s: Spannable, what: Any, start: Int, end: Int) {
                if (composing && !writing && !queued) queued = post(finish)
            }
            override fun onSpanChanged(s: Spannable, what: Any, a: Int, b: Int, c: Int, d: Int) {}
        }
        private val changes = object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {}
            override fun afterTextChanged(s: Editable?) = report()
        }
        init {
            setSingleLine(!multiline)
            if (multiline) {
                gravity = Gravity.START or Gravity.TOP
                isVerticalScrollBarEnabled = true
            }
            addTextChangedListener(changes)
            watch()
        }
        private fun watch() {
            text?.let { it.setSpan(spans, 0, it.length, Spanned.SPAN_INCLUSIVE_INCLUSIVE) }
        }
        fun enableSubmit(submit: () -> Unit) {
            setOnEditorActionListener { _, action, event ->
                if (writing || composing) return@setOnEditorActionListener false
                if (event != null) {
                    if ((event.keyCode != KeyEvent.KEYCODE_ENTER && event.keyCode != KeyEvent.KEYCODE_NUMPAD_ENTER)
                        || event.isAltPressed || event.isMetaPressed || event.isCtrlPressed
                    ) return@setOnEditorActionListener false
                    if (event.action != KeyEvent.ACTION_DOWN || event.repeatCount != 0)
                        return@setOnEditorActionListener true
                } else when (action) {
                    EditorInfo.IME_NULL, EditorInfo.IME_ACTION_DONE, EditorInfo.IME_ACTION_GO,
                    EditorInfo.IME_ACTION_SEND, EditorInfo.IME_ACTION_SEARCH -> Unit
                    else -> return@setOnEditorActionListener false
                }
                submit()
                true
            }
        }
        fun disconnect() {
            writing = true
            setOnEditorActionListener(null)
            removeCallbacks(finish)
            removeTextChangedListener(changes)
            text?.removeSpan(spans)
        }
        fun write(value: String) {
            val old = text.toString()
            if (old == value) return
            val start = (selectionStart + value.length - old.length).coerceIn(0, value.length)
            val end = (selectionEnd + value.length - old.length).coerceIn(0, value.length)
            fun boundary(i: Int) = if (i in 1 until value.length && value[i].isLowSurrogate()) i - 1 else i
            writing = true
            try {
                text?.removeSpan(spans)
                setText(value)
                setSelection(boundary(start), boundary(end))
                watch()
            } finally { writing = false }
        }
        private fun marked(): Boolean {
            if (BaseInputConnection.getComposingSpanStart(text) < 0) return false
            if (!composing) {
                composing = true
                send(null)
            }
            return true
        }
        private fun report() {
            if (writing || marked()) return
            composing = false
            send(text.toString())
        }
    }
    fun setHint(id: Long, hint: String) { (controls[id] as EditText).hint = hint }

    // Layout fields are unsigned 16-bit logical lengths in Rust declaration order.
    fun create(tag: Int, id: Long, parent: Long, layout: Long = 0, edges: Long = 0) {
        val kind = if (tag and 15 == 15) (tag ushr 12) and 255 else tag and 15
        val flags = (tag ushr 4) and 255
        val fillBits = tag ushr 20
        val placement = flags and 15
        check(controls[id] == null)
        fun length(shift: Int) = dp((layout ushr shift).toInt() and 0xffff)
        val view = when (kind) {
            1, 2 -> Stack(context, length(32)).apply {
                val inset = length(48)
                setPadding(inset, inset, inset, inset)
                orientation = if (kind == 1) LinearLayout.VERTICAL else LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER
            }
            21 -> destination(id, (layout ushr 32).toInt())
            16 -> Switch(context).apply {
                setOnCheckedChangeListener { v, on ->
                    if (writingLevel !== v) adjusted(id, if (on) 1 else 0)
                }
            }
            17 -> SeekBar(context).apply {
                max = (layout ushr 32).toInt() and 0xffff
                min = (layout ushr 48).toInt()
                setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                    override fun onProgressChanged(v: SeekBar, n: Int, user: Boolean) {
                        if (user) adjusted(id, n)
                    }
                    override fun onStartTrackingTouch(v: SeekBar) {}
                    override fun onStopTrackingTouch(v: SeekBar) {}
                })
            }
            18 -> ProgressBar(context, null, android.R.attr.progressBarStyleHorizontal).apply {
                isIndeterminate = false
                max = (layout ushr 32).toInt() and 0xffff
            }
            14 -> ActionSurface(context).apply {
                setOnClickListener { clicked(id) }
                if (((layout ushr 32) and 1L) != 0L) notify = { code -> interaction(id,code) }
            }
            12 -> {
                val flags = (layout ushr 32).toInt()
                val horizontal = (flags and 1) != 0
                val show = (flags and 2) != 0
                val viewport: FrameLayout = if (horizontal) HorizontalScrollView(context) else ScrollView(context)
                viewport.isHorizontalScrollBarEnabled = horizontal && show
                viewport.isVerticalScrollBarEnabled = !horizontal && show
                viewport.isNestedScrollingEnabled = (flags and 8) != 0
                val mode = (flags ushr 5) and 3
                if (mode != 0) viewport.overScrollMode = mode - 1
                if ((flags and 4) != 0) {
                    val density = context.resources.displayMetrics.density
                    viewport.setOnScrollChangeListener { _, x, y, _, _ ->
                        val child = viewport.getChildAt(0) ?: return@setOnScrollChangeListener
                        val maximum = if (horizontal) child.width - viewport.width else child.height - viewport.height
                        scrolled(id, ((if (horizontal) x else y) / density).roundToInt().coerceAtLeast(0),
                            (maximum / density).roundToInt().coerceAtLeast(0))
                    }
                }
                viewport
            }
            10 -> FrameLayout(context).apply {
                val inset = length(48)
                setPadding(inset, inset, inset, inset)
            }
            3 -> TextView(context).apply {
                gravity = Gravity.CENTER
                textSize = 17f
            }
            9, 20, 37 -> Editor(context, kind == 20) { edited(id, it) }.apply {
                if (kind == 37) {
                    val face = typeface
                    inputType = android.text.InputType.TYPE_CLASS_TEXT or
                        android.text.InputType.TYPE_TEXT_VARIATION_PASSWORD
                    typeface = face
                    isSaveEnabled = false
                }
            }
            4, 23 -> (if (kind == 23) StyledButton(context) else Button(context)).apply {
                if (this is StyledButton && ((layout ushr 32) and 1L) != 0L) notify = { code -> interaction(id,code) }
                isAllCaps = false
                if (placement != 0) {
                    stateListAnimator = null
                    elevation = 0f
                }
                setOnClickListener { clicked(id) }
            }
            else -> error("Unknown control type $kind")
        }
        val floor = if (view is Button || view is EditText) dp(48) else 0
        val width = maxOf(floor, length(0))
        val height = maxOf(floor, length(16))
        if (view is TextView) {
            if (width > 0) view.minWidth = width
            if (height > 0) view.minHeight = height
        }
        if (width > 0) view.minimumWidth = width
        if (height > 0) view.minimumHeight = height
        controls.put(id, view)
        if (kind == 21) return
        val wrap = ViewGroup.LayoutParams.WRAP_CONTENT
        val w = if (fillBits and 1 != 0) ViewGroup.LayoutParams.MATCH_PARENT else if (kind == 12 || flags and 16 != 0) width else wrap
        val h = if (fillBits and 2 != 0) ViewGroup.LayoutParams.MATCH_PARENT else if (kind == 12 || flags and 32 != 0) height else wrap
        val container = controls[parent]
        if (parent == 0L) {
            root.addView(view, FrameLayout.LayoutParams(w, h, Gravity.CENTER))
        } else if (container is ActionSurface) {
            view.importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
            container.addView(view, FrameLayout.LayoutParams(w, h, Gravity.CENTER))
        } else if (container is ScrollView || container is HorizontalScrollView) {
            val x = if (container is ScrollView && w == wrap) ViewGroup.LayoutParams.MATCH_PARENT else w
            val y = if (container is HorizontalScrollView && h == wrap) ViewGroup.LayoutParams.MATCH_PARENT else h
            (container as FrameLayout).addView(view, FrameLayout.LayoutParams(x, y, Gravity.TOP or Gravity.START))
        } else if (controls[parent] is FrameLayout) {
            val horizontal = when (placement) {
                10 -> Gravity.LEFT
                1, 4, 7 -> Gravity.START
                3, 6, 9 -> Gravity.END
                else -> Gravity.CENTER_HORIZONTAL
            }
            val vertical = when (placement) {
                in 1..3, 10 -> Gravity.TOP
                in 7..9 -> Gravity.BOTTOM
                else -> Gravity.CENTER_VERTICAL
            }
            val params = FrameLayout.LayoutParams(w, h, horizontal or vertical)
            if (edges != 0L) {
                fun edge(shift: Int) = dp((edges ushr shift).toInt() and 0xffff)
                val start = edge(0)
                val top = edge(16)
                val end = edge(32)
                val bottom = edge(48)
                // FrameLayout applies the full margin difference on a centered axis.
                val first = if (horizontal == Gravity.CENTER_HORIZONTAL) (3*start + end + 2)/4 else start
                val upper = if (vertical == Gravity.CENTER_VERTICAL) (3*top + bottom + 2)/4 else top
                params.marginStart = first
                params.marginEnd = start + end - first
                params.topMargin = upper
                params.bottomMargin = top + bottom - upper
            }
            (controls[parent] as FrameLayout).addView(view, params)
        } else {
            val stack = controls[parent] as Stack
            val weight = if (flags and 64 == 0) 0f else (edges and 0xffffL).toFloat()
            val vertical = stack.orientation == LinearLayout.VERTICAL
            val params = LinearLayout.LayoutParams(
                if (weight > 0f && !vertical) 0 else w,
                if (weight > 0f && vertical) 0 else h,
                weight
            )
            if (stack.childCount > 0) {
                if (stack.orientation == LinearLayout.VERTICAL) params.topMargin = stack.gap
                else params.marginStart = stack.gap
            }
            stack.addView(view, params)
        }
    }

    fun translate(id: Long, x: Float, y: Float) {
        val view = checkNotNull(controls[id])
        val density = context.resources.displayMetrics.density
        view.translationX = x * density
        view.translationY = y * density
    }

    fun setPaint(id: Long, background: Int, foreground: Int, radius: Int) {
        val view = checkNotNull(controls[id])
        if (view is StyledButton) view.restoreDefaults(background, foreground)
        if (foreground != 0 && view is TextView && view.currentTextColor != foreground) {
            view.setTextColor(foreground)
        }
        if (background == 0) return
        // Retain the native button and its ripple when repainting.
        val current = view.background
        val existing = when (current) {
            is Fill -> current
            is RippleDrawable -> if (current.numberOfLayers > 0) current.getDrawable(0) as? Fill else null
            else -> null
        }
        if (existing != null) {
            existing.setColor(background)
            val corners = dp(radius).toFloat()
            if (existing.cornerRadius != corners) {
                existing.cornerRadius = corners
                if (view is ScrollView || view is HorizontalScrollView) view.clipToOutline = radius > 0
            }
            return
        }
        val fill = Fill().apply {
            cornerRadius = dp(radius).toFloat()
            setColor(background)
        }
        if (view is Button) {
            view.backgroundTintList = null
            view.background = RippleDrawable(ColorStateList.valueOf(0x32000000), fill, null)
            if (view is StyledButton) view.restorePadding()
        } else {
            view.background = fill
            if (radius > 0 && (view is ScrollView || view is HorizontalScrollView)) view.clipToOutline = true
        }
    }

    fun setText(id: Long, text: String) {
        dialogs[id]?.let {
            it.dialog.setTitle(text)
            it.title.text = text
            it.title.visibility = if (text.isEmpty()) View.GONE else View.VISIBLE
            return
        }
        val view = checkNotNull(controls[id])
        if (view is ActionSurface || view is Switch || view is ProgressBar) {
            view.contentDescription = text
            return
        }
        view as TextView
        if (view is Editor) view.write(text) else view.text = text
    }
    fun setEnabled(id: Long, enabled: Boolean) { controls[id].isEnabled = enabled }

    fun remove(id: Long) {
        speech.remove(id)
        if (dialogs[id] != null) {
            releaseDialog(id)
            controls.remove(id)
            return
        }
        val view = checkNotNull(controls[id])
        if (view is ActionSurface) view.disconnect()
        if (view is StyledButton) view.notify = null
        if (view is Button) view.setOnClickListener(null)
        if (view is Switch) view.setOnCheckedChangeListener(null)
        if (view is SeekBar) view.setOnSeekBarChangeListener(null)
        if (view is Editor) view.disconnect()
        if (view is ScrollView || view is HorizontalScrollView) view.setOnScrollChangeListener(null)
        val parent = view.parent as ViewGroup
        parent.removeView(view)
        controls.remove(id)
        if (parent is LinearLayout && parent.childCount > 0) {
            val first = parent.getChildAt(0)
            val layout = first.layoutParams as LinearLayout.LayoutParams
            layout.topMargin = 0
            layout.marginStart = 0
            first.layoutParams = layout
        }
    }

    fun applyPacked(bytes: ByteArray) {
        val input = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN)
        while (input.hasRemaining()) {
            val tag = input.get().toInt() and 0xff
            val id = input.long
            val op = if (tag == 15) input.get().toInt() and 0xff else tag and 15
            when (op) {
                22 -> showPresentation(id)
                in 1..4, 9, 10, 12, 14, 16, 17, 18, 20, 21, 23, 37 -> {
                    val parent = input.long
                    val layout = input.long
                    if (tag == 15 || tag ushr 4 == 15) {
                        var placement = input.get().toInt() and 0xff
                        var fillBits = 0
                        if (placement and 15 == 15) {
                            val extra = input.get().toInt() and 255
                            placement = (placement and 240) or (extra and 15)
                            fillBits = extra ushr 4
                        }
                        val kind = if (tag == 15) (op shl 12) or 15 else op
                        create(kind or (placement shl 4) or (fillBits shl 20), id, parent, layout, input.long)
                    } else create(tag, id, parent, layout)
                    if (op != 9 && op != 20 && op != 37) continue
                }
                28 -> {
                    val flags = input.get().toInt() and 255
                    fun read(bit: Int): String? {
                        if ((flags and bit) == 0) return null
                        val size = input.int
                        require(size in 0..input.remaining())
                        val value = String(bytes, input.position(), size, Charsets.UTF_8)
                        input.position(input.position() + size)
                        return value
                    }
                    accessibility(id, flags, read(1), read(2), read(4))
                }
                27 -> {
                    val edges = input.long
                    val settings = input.get().toInt() and 255
                    val gap = if ((settings and 128) == 0) 0 else input.short.toInt() and 65535
                    contentLayout(id, edges, settings or (gap shl 8))
                }
                26 -> decorate(id, input.long, input.long, input.long)
                25 -> typography(id, input.long)
                24 -> when (val action = input.get().toInt()) {
                    // This host reports no caret.
                    5 -> Unit
                    6 -> {
                        val field = controls[id] as Editor
                        val (from, to) = input.int to input.int
                        field.setSelection(from.coerceIn(0, field.length()), to.coerceIn(0, field.length()))
                    }
                    else -> fieldCommand(id, action)
                }
                19 -> setLevel(id, input.short.toInt() and 0xffff)
                13 -> jump(id, input.long)
                11 -> translate(id, input.float, input.float)
                5 -> Unit
                6 -> setEnabled(id, input.get().toInt() != 0)
                7 -> remove(id)
                8 -> setPaint(id, input.int, input.int, input.short.toInt() and 0xffff)
                else -> error("Unknown command $op")
            }
            if (op == 5 || op == 9 || op == 20) {
                val size = input.int
                require(size in 0..input.remaining())
                val value = String(bytes, input.position(), size, Charsets.UTF_8)
                if (op == 9 || op == 20) setHint(id, value) else setText(id, value)
                input.position(input.position() + size)
            }
        }
    }

    fun disconnect() {
        while (dialogs.size() > 0) releaseDialog(dialogs.keyAt(dialogs.size()-1))
        for (index in 0 until controls.size()) {
            (controls.valueAt(index) as? ActionSurface)?.disconnect()
            (controls.valueAt(index) as? StyledButton)?.notify = null
            (controls.valueAt(index) as? Button)?.setOnClickListener(null)
            (controls.valueAt(index) as? Editor)?.disconnect()
            val view = controls.valueAt(index)
            if (view is ScrollView || view is HorizontalScrollView) view.setOnScrollChangeListener(null)
        }
        speech.clear()
        controls.clear()
        root.removeAllViews()
    }
}
