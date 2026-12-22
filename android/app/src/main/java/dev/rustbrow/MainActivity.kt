package dev.rustbrow

import android.app.Activity
import android.os.Bundle
import android.view.inputmethod.InputMethodManager
import android.content.Context
import android.graphics.Color
import android.view.inputmethod.EditorInfo
import android.webkit.WebView
import android.webkit.WebViewClient
import android.webkit.WebResourceRequest
import android.widget.*

class MainActivity : Activity() {
    companion object { init { System.loadLibrary("rustbrow") } }
    private external fun normalize(input: String): String?
    private lateinit var browser: WebView
    private lateinit var address: EditText
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setBackgroundColor(Color.rgb(33,36,43)) }
        val bar = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        fun button(label: String, action: () -> Unit) {
            bar.addView(Button(this).apply { text = label; minWidth = 0; setPadding(8,0,8,0); setOnClickListener { action() } })
        }
        button("←") { if (browser.canGoBack()) browser.goBack() }
        button("→") { if (browser.canGoForward()) browser.goForward() }
        address = EditText(this).apply {
            setSingleLine(true); hint = "Address or search"; setTextColor(Color.WHITE)
            imeOptions = EditorInfo.IME_ACTION_GO
            setOnEditorActionListener { _, _, _ -> navigate(); true }
        }
        bar.addView(address, LinearLayout.LayoutParams(0, -2, 1f))
        button("Go") { navigate() }
        root.addView(bar)
        browser = WebView(this).apply {
            settings.javaScriptEnabled = true
            settings.domStorageEnabled = true
            settings.allowFileAccess = false
            settings.allowContentAccess = false
            webViewClient = object : WebViewClient() {
                override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean =
                    request.url.scheme !in listOf("http", "https")
                override fun onPageFinished(view: WebView, url: String) {
                    if (!address.hasFocus()) address.setText(url)
                }
            }
        }
        root.addView(browser, LinearLayout.LayoutParams(-1, 0, 1f))
        setContentView(root)
        browser.loadUrl("https://duckduckgo.com")
    }
    private fun navigate() {
        val url = normalize(address.text.toString())
        if (!url.isNullOrEmpty()) {
            browser.loadUrl(url)
            (getSystemService(Context.INPUT_METHOD_SERVICE) as InputMethodManager).hideSoftInputFromWindow(address.windowToken, 0)
            address.clearFocus()
        }
    }
    @Deprecated("Use system back dispatcher")
    override fun onBackPressed() { if (browser.canGoBack()) browser.goBack() else super.onBackPressed() }
}
