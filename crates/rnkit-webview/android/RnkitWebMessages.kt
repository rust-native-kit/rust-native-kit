package dev.rnkit.webview

import android.webkit.WebView
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import java.util.function.BiConsumer
import java.util.function.BiFunction

/**
 * Gives the page an object `rnkit` with `postMessage`. Only AndroidX tells
 * which address a message came from. False on a web view too old for it.
 */
class RnkitWebMessages : BiFunction<WebView, BiConsumer<String, String>, Boolean> {
    override fun apply(view: WebView, receive: BiConsumer<String, String>): Boolean {
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.WEB_MESSAGE_LISTENER)) return false
        WebViewCompat.addWebMessageListener(view, "rnkit", setOf("*")) { _, message, origin, main, _ ->
            val text = message.data
            if (main && text != null) receive.accept(text, origin.toString())
        }
        return true
    }
}
