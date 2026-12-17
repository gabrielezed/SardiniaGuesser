package dev.dioxus.main

import android.net.Uri
import androidx.activity.OnBackPressedCallback
import android.webkit.WebView
import androidx.activity.result.contract.ActivityResultContracts
import androidx.webkit.JavaScriptReplyProxy
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import org.json.JSONObject

typealias BuildConfig = io.github.gabrielezed.sardiniaguesser.BuildConfig

class MainActivity : WryActivity() {
    override val handleBackNavigation = false
    private lateinit var back: OnBackPressedCallback

    // Called on the UI thread through Wry. Home leaves predictive exit to Android.
    fun setGameBack(enabled: Boolean) {
        back.isEnabled = enabled
    }

    private var reply: JavaScriptReplyProxy? = null
    private var data = ""
    private val save = registerForActivityResult(ActivityResultContracts.CreateDocument("application/json")) { finishFile(it) }
    private val open = registerForActivityResult(ActivityResultContracts.OpenDocument()) { finishFile(it) }

    override fun onWebViewCreate(webView: WebView) {
        if (::back.isInitialized) back.remove()
        back = object : OnBackPressedCallback(false) {
            override fun handleOnBackPressed() {
                if (reply == null) webView.evaluateJavascript("window.player?.back()", null)
            }
        }
        onBackPressedDispatcher.addCallback(this, back)
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.WEB_MESSAGE_LISTENER)) return
        WebViewCompat.addWebMessageListener(webView, "documentsBridge",
            setOf("http://dioxus.index.html", "https://dioxus.index.html")) { _, message, _, main, proxy ->
            if (main && reply == null) {
                reply = proxy
                data = message.data.orEmpty()
                runCatching {
                    if (data.isEmpty()) open.launch(arrayOf("application/json", "text/plain", "application/octet-stream"))
                    else save.launch("SardiniaGuesser.json")
                }.onFailure { finishFile(null) }
            }
        }
    }

    private fun finishFile(uri: Uri?) {
        val callback = reply ?: return
        Thread {
            val result = runCatching {
                if (uri == null) null
                else if (data.isEmpty()) {
                    contentResolver.openInputStream(uri)!!.bufferedReader().use { reader ->
                        val text = StringBuilder()
                        val buffer = CharArray(8192)
                        while (true) {
                            val count = reader.read(buffer)
                            if (count < 0) break
                            require(text.length + count <= 8388608)
                            text.append(buffer, 0, count)
                        }
                        text.toString()
                    }
                } else {
                    contentResolver.openOutputStream(uri, "wt")!!.use { it.write(data.toByteArray()) }
                    ""
                }
            }.getOrNull()
            runOnUiThread {
                reply = null
                data = ""
                if (!isDestroyed) callback.postMessage(JSONObject().put("result", result ?: JSONObject.NULL).toString())
            }
        }.start()
    }
}
