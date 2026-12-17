package dev.rnkit

import android.app.Activity
import android.os.Bundle
import android.util.Log
import android.view.inputmethod.BaseInputConnection
import android.view.inputmethod.EditorInfo
import android.widget.ImageView
import android.graphics.drawable.BitmapDrawable
import android.widget.Button
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView

/** Runs on the UI thread of a debug build. Exercise the real EditText connection. */
class FieldProbeActivity : Activity() {
    private var host: Host? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val mode = intent.getStringExtra("mode") ?: "rust"
        val root = FrameLayout(this)
        setContentView(root)
        fun open(previous: Long): Host = if (mode == "rust") NativeCounterHost(root, previous, 2)
            else CounterHost(root, mode == "packed", previous, 2)
        if (mode == "pinch") {
            host = NativeCounterHost(root, 0L, 17)
            root.post {
                checkOrbit(root.getChildAt(0) as LinearLayout)
                Log.i("RNKitFields", "pinch passed")
                finish()
            }
            return
        }
        if (mode == "photos") {
            host = NativeCounterHost(root, 0L, 5)
            root.post { checkPhotos(root.getChildAt(0) as LinearLayout) }
            return
        }
        if (mode == "cards") {
            host = NativeCounterHost(root, 0L, 4)
            root.post { checkCards(root.getChildAt(0) as LinearLayout) }
            return
        }
        if (mode == "inbox") {
            // This probe supplies its own IME through the real EditText
            // connection. A second keyboard can asynchronously finish the
            // first composition, well before the history reply arrives.
            window.addFlags(android.view.WindowManager.LayoutParams.FLAG_ALT_FOCUSABLE_IM)
            host = NativeCounterHost(root, 0L, 33)
            root.post { checkInbox(root) }
            return
        }
        if (mode == "history") {
            host = NativeCounterHost(root, 0L, 3)
            root.post { checkHistory(root.getChildAt(0) as LinearLayout) }
            return
        }
        host = open(0)
        root.post {
            val stack = root.getChildAt(0) as LinearLayout
            val draft = stack.getChildAt(0) as EditText
            val preview = stack.getChildAt(1) as TextView
            val code = stack.getChildAt(2) as EditText
            val number = stack.getChildAt(3) as TextView
            val actions = stack.getChildAt(4) as LinearLayout
            val plus = actions.getChildAt(0) as Button
            check(draft.hint == "메시지" && code.hint == "숫자만")
            check(draft.requestFocus())
            val ime = checkNotNull(draft.onCreateInputConnection(EditorInfo()))
            for (part in listOf("ㅎ", "하", "한")) {
                check(ime.setComposingText(part, 1))
                check(preview.text.isEmpty()) { "Premature commit: ${preview.text}" }
            }
            // A candidate-confirming Return must leave the committed model
            // and counter untouched, including the Kotlin and packed hosts.
            check(ime.performEditorAction(EditorInfo.IME_ACTION_DONE))
            check((actions.getChildAt(1) as TextView).text == "0")
            repeat(100) { plus.performClick() }
            check((actions.getChildAt(1) as TextView).text == "100")
            check(draft.hasFocus() && draft.selectionStart == 1 && draft.text.toString() == "한")
            check(BaseInputConnection.getComposingSpanStart(draft.text) == 0)
            check(ime.finishComposingText())
            root.post {
                check(preview.text == "한") { "Span-only commit lost: ${preview.text}" }
                check(ime.commitText("🙂", 1))
                check(preview.text == "한🙂")
                check(code.requestFocus())
                check(ime.performEditorAction(EditorInfo.IME_ACTION_DONE))
                check((actions.getChildAt(1) as TextView).text == "101")
                val digits = checkNotNull(code.onCreateInputConnection(EditorInfo()))
                check(digits.commitText("123", 1))
                check(number.text == "123")
                code.setSelection(1)
                check(digits.commitText("가🙂", 1))
                check(code.text.toString() == "123" && number.text == "123")
                check(code.selectionStart == 1) { "Rejected cursor: ${code.selectionStart}" }
                host = open(host!!.detach())
                val next = root.getChildAt(0) as LinearLayout
                draft.append("stale")
                check((next.getChildAt(0) as EditText).text.toString() == "한🙂")
                val row = next.getChildAt(4) as LinearLayout
                val replacement = next.getChildAt(0) as EditText
                check(replacement.requestFocus())
                val nextIme = checkNotNull(replacement.onCreateInputConnection(EditorInfo()))
                check(nextIme.performEditorAction(EditorInfo.IME_ACTION_DONE))
                check((row.getChildAt(1) as TextView).text == "102")
                (row.getChildAt(2) as Button).performClick()
                check((next.getChildAt(2) as EditText).text.isEmpty())
                check((next.getChildAt(1) as TextView).text.isEmpty())
                Log.i("RNKitFields", "$mode passed")
                finish()
            }
        }
    }

    private fun checkInbox(root: FrameLayout) {
        fun visible(view: android.view.View): Sequence<android.view.View> = sequence {
            if (view.visibility == android.view.View.VISIBLE) {
                yield(view)
                if (view is android.view.ViewGroup) {
                    for (i in 0 until view.childCount) yieldAll(visible(view.getChildAt(i)))
                }
            }
        }
        fun button(name: String) = visible(root).filterIsInstance<Button>().single { it.text.toString() == name }
        fun has(line: String) = visible(root).filterIsInstance<TextView>().any { it.text.toString() == line }
        fun after(reason: String, ready: () -> Boolean, action: () -> Unit) {
            val deadline = android.os.SystemClock.uptimeMillis() + 4500
            fun checkNext() {
                if (isDestroyed || isFinishing) return
                if (ready()) action() else {
                    check(android.os.SystemClock.uptimeMillis() < deadline) { "Inbox timed out: $reason" }
                    root.postDelayed({ checkNext() }, 20)
                }
            }
            root.postOnAnimation { checkNext() }
        }
        val rows = visible(root).filterIsInstance<RnkitList>().single()
        val draft = visible(root).filterIsInstance<EditText>().single()
        val layout = rows.layoutManager as androidx.recyclerview.widget.LinearLayoutManager
        val data = checkNotNull(rows.adapter)
        fun position() = layout.findFirstVisibleItemPosition()
        fun anchor(index: Int) {
            val first = checkNotNull(layout.findViewByPosition(index))
            check(position() == index && first.top == -19 && data.getItemId(index) == 1_000_000L) {
                "Inbox anchor ${position()} top=${first.top} id=${data.getItemId(index)}"
            }
        }
        fun firstPhoto() = layout.findViewByPosition(100)?.let { first ->
            visible(first).filterIsInstance<ImageView>().firstOrNull { it.drawable is BitmapDrawable }
        }
        fun send(line: String) {
            check(visible(root).filterIsInstance<EditText>().single() === draft)
            check(draft.text.toString() == line)
            check(draft.requestFocus())
            val editor = checkNotNull(draft.onCreateInputConnection(EditorInfo()))
            check(editor.performEditorAction(EditorInfo.IME_ACTION_DONE))
            after("posted message", { has(line) && has("100,101개") }) {
                check(data.itemCount == 100101 && data.getItemId(100100) == 1_100_000L)
                check(draft.text.isEmpty() && !button("전송").isEnabled)
                check(!rows.canScrollVertically(1) && rows.childCount in 1..8)
                Log.i("RNKitFields", "inbox count=100101 anchor=1000000 offset=-19px, ${rows.childCount} visible")
                Log.i("RNKitFields", "inbox passed")
                finish()
            }
        }
        check(data.itemCount == 100000)
        layout.scrollToPositionWithOffset(0, -19)
        check(draft.requestFocus())
        after("focused editor", { root.hasWindowFocus() && draft.hasFocus() && layout.findViewByPosition(0)?.top == -19 }) {
            anchor(0)
            check(button("이전 대화").performClick())
            val ime = checkNotNull(draft.onCreateInputConnection(EditorInfo()))
            for (part in listOf("ㅎ","하","한")) check(ime.setComposingText(part, 1))
            check(BaseInputConnection.getComposingSpanStart(draft.text) == 0)
            after("prepend and image", { has("100,100개") && firstPhoto() != null }) {
                anchor(100)
                check(draft.hasFocus() && draft.text.toString() == "한")
                check(draft.selectionStart == 1 && draft.selectionEnd == 1)
                check(BaseInputConnection.getComposingSpanStart(draft.text) == 0)
                check(BaseInputConnection.getComposingSpanEnd(draft.text) == 1)
                check(!button("전송").isEnabled)
                check(ime.performEditorAction(EditorInfo.IME_ACTION_DONE))
                check(draft.text.toString() == "한" && data.itemCount == 100100)
                check(BaseInputConnection.getComposingSpanStart(draft.text) == 0)
                check(ime.finishComposingText())
                check(ime.commitText("강에서 만나요 🌿", 1))
                val line = "한강에서 만나요 🌿"
                after("composition committed", { button("전송").isEnabled }) {
                    check(draft.text.toString() == line)
                    val cell = checkNotNull(layout.findViewByPosition(101))
                    val open = visible(cell).first { it.isClickable && it.contentDescription?.contains("저녁 구름") == true }
                    check(open.performClick())
                    after("detail", { has("보관하기") }) {
                        check(button("보관하기").performClick())
                        after("thread", { draft.isShown }) {
                            check(button("보관함").performClick())
                            after("archive", { has("마지막으로 보관한 문장") && has("저녁 구름이 예쁘다") }) {
                                check(button("대화").performClick())
                                after("tab retained", { draft.isShown && position() == 100 }) {
                                    anchor(100)
                                    send(line)
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    private fun checkPhotos(stack: LinearLayout) {
        val rows = stack.getChildAt(0) as RnkitList
        val actions = stack.getChildAt(1) as LinearLayout
        val layout = rows.layoutManager as androidx.recyclerview.widget.LinearLayoutManager
        fun press(i: Int) { actions.getChildAt(i).performClick() }
        fun photo(i: Int): ImageView? {
            val frame = layout.findViewByPosition(i) as? FrameLayout
            return (frame?.getChildAt(0) as? LinearLayout)?.getChildAt(0) as? ImageView
        }
        fun bitmap(i: Int) = (photo(i)?.drawable as? BitmapDrawable)?.bitmap
        fun waitFor(i: Int, retries: Int = 150, done: () -> Unit) {
            check(retries>0) { "Photo $i did not load" }
            if (bitmap(i) != null) done() else rows.postDelayed({waitFor(i,retries-1,done)},30)
        }
        val first = checkNotNull(photo(0))
        val initialHeight = first.height
        check(rows.adapter?.itemCount == 100000 && rows.childCount in 1..8)
        press(0)
        waitFor(1) {
            waitFor(0) {
                check(first === photo(0) && bitmap(1) !== bitmap(0))
                press(0)
                check(bitmap(1) === bitmap(0))
                val thumb = checkNotNull(bitmap(0))
                check(first.height == initialHeight && thumb.width < 768 && thumb.height < 512)
                Log.i("RNKitFields","100000 photos, ${rows.childCount} visible, ${thumb.width}x${thumb.height} decoded")
                press(1)
                rows.postDelayed({
                    check(photo(50000) != null)
                    press(2)
                    waitFor(99999) {
                        press(3)
                        waitFor(0) {
                            check(bitmap(0) === bitmap(1) && photo(0)?.height == initialHeight)
                            Log.i("RNKitFields","photos passed")
                            finish()
                        }
                    }
                },90)
            }
        }
    }

    private fun checkCards(stack: LinearLayout) {
        val rows = stack.getChildAt(0) as RnkitList
        val actions = stack.getChildAt(1) as LinearLayout
        val status = stack.getChildAt(2) as TextView
        val layout = rows.layoutManager as androidx.recyclerview.widget.LinearLayoutManager
        fun press(i: Int) { actions.getChildAt(i).performClick() }
        fun frame(block: () -> Unit) {
            rows.postOnAnimation { rows.postOnAnimation { block() } }
        }
        fun card(i: Int): LinearLayout {
            val frame = layout.findViewByPosition(i) as FrameLayout
            check(frame.childCount == 1)
            return frame.getChildAt(0) as LinearLayout
        }
        fun pick(i: Int) = card(i).getChildAt(1) as Button
        check(rows.adapter?.itemCount == 100000 && rows.childCount in 1..8)
        Log.i("RNKitFields","100000 cards, ${rows.childCount} visible")
        val first = pick(0)
        first.performClick()
        pick(1).performClick()
        check(first.text == "Pick" && pick(1).text == "Picked" && status.text == "Selected 1000001")
        press(1)
        frame {
            check(pick(0) === first)
            val labels = card(1).getChildAt(0) as LinearLayout
            check((labels.getChildAt(1) as TextView).text == "수정된 메시지")
            press(2)
            frame {
                check(pick(99999).text == "Pick")
                press(3)
                frame {
                    check(pick(1).text == "Picked")
                    press(0)
                    frame {
                        check(pick(101).text == "Picked" && layout.findFirstVisibleItemPosition() == 100)
                        press(4)
                        check(pick(101).text == "Pick")
                        Log.i("RNKitFields", "cards passed")
                        finish()
                    }
                }
            }
        }
    }

    private fun checkHistory(stack: LinearLayout) {
        val rows = stack.getChildAt(0) as RnkitList
        val actions = stack.getChildAt(1) as LinearLayout
        val draft = stack.getChildAt(2) as EditText
        val preview = stack.getChildAt(3) as TextView
        val layout = rows.layoutManager as androidx.recyclerview.widget.LinearLayoutManager
        val data = checkNotNull(rows.adapter)
        val original = rows.getChildAt(2)
        fun frame(block: () -> Unit) {
            rows.postOnAnimation { rows.postOnAnimation { block() } }
        }
        fun press(i: Int) { actions.getChildAt(i).performClick() }
        fun anchor(index: Int) {
            val visible = layout.findFirstVisibleItemPosition()
            check(visible == index) { "Expected row $index after updates, got $visible" }
            val row = checkNotNull(layout.findViewByPosition(index))
            check(rows.getChildItemId(row) == 1050000L && row.top == -19)
            check((row as TextView).text.startsWith("1050000"))
            check(rows.childCount in 1..10)
        }
        check(data.itemCount == 100000 && rows.childCount in 1..10)
        press(2)
        frame {
            check(rows.getChildAt(2) === original && (original as TextView).text.contains("수정된"))
            layout.scrollToPositionWithOffset(50000, -19)
            frame {
                anchor(50000)
                check(draft.requestFocus())
                val ime = checkNotNull(draft.onCreateInputConnection(EditorInfo()))
                for (part in listOf("ㅎ","하","한")) check(ime.setComposingText(part, 1))
                // Multiple arrivals in one turn, before RecyclerView's next layout.
                val anchored = checkNotNull(layout.findViewByPosition(50000))
                repeat(3) { press(0) }
                frame {
                    anchor(50300)
                    check(layout.findViewByPosition(50300) === anchored)
                    press(1)
                    frame {
                        anchor(50300)
                        press(3)
                        frame {
                            anchor(50300)
                            check(draft.hasFocus() && draft.selectionStart == 1 && preview.text.isEmpty())
                            check(ime.finishComposingText())
                            Log.i("RNKitFields", "count=${data.itemCount} visible=${rows.childCount} id=1050000 offset=-19px")
                            press(4)
                            repeat(2) { press(3) }
                            frame {
                                check(preview.text == "한" && !rows.canScrollVertically(1))
                                check((rows.getChildAt(rows.childCount - 1) as TextView).text.startsWith("1100002"))
                                press(3)
                                frame {
                                    check(!rows.canScrollVertically(1) && data.itemCount == 100304)
                                    check((rows.getChildAt(rows.childCount - 1) as TextView).text.startsWith("1100003"))
                                    Log.i("RNKitFields", "history passed")
                                    finish()
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    override fun onDestroy() {
        host?.dispose()
        super.onDestroy()
    }
}
