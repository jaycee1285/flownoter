package com.joverse.flownoter

import android.annotation.SuppressLint
import android.graphics.Color
import android.os.Bundle
import android.util.Log
import android.view.View
import java.io.File
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.appcompat.app.AppCompatActivity
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat

// Edge-to-edge is enforced on Android 15+, so the WebView would draw under the status bar and the
// gesture bar. The content view is padded by the system-bar (and cutout, keyboard) insets instead:
// nothing is drawn or tappable under either bar, and the page sees the remaining size as its
// innerWidth/innerHeight. The bars themselves are painted with the theme background (AndroidChrome).
class MainActivity : TauriActivity() {
  private lateinit var storagePermissionHelper: StoragePermissionHelper

  override fun onCreate(savedInstanceState: Bundle?) {
    // No logcat in the loop: an uncaught JVM exception is written where it can be read. syncthing/
    // reaches the laptop once storage access is granted; Download/ works before that.
    val previous = Thread.getDefaultUncaughtExceptionHandler()
    Thread.setDefaultUncaughtExceptionHandler { thread, error ->
      val text = "flownoter JVM crash on " + thread.name + "\n" + Log.getStackTraceString(error)
      for (path in listOf("/storage/emulated/0/syncthing/syncthing/flownoter-crash.txt", "/storage/emulated/0/Download/flownoter-crash.txt")) {
        try { File(path).writeText(text) } catch (_: Exception) {}
      }
      previous?.uncaughtException(thread, error)
    }
    storagePermissionHelper = StoragePermissionHelper(this)
    super.onCreate(savedInstanceState)
    val content = findViewById<View>(android.R.id.content)
    ViewCompat.setOnApplyWindowInsetsListener(content) { v, insets ->
      val bars = insets.getInsets(
        WindowInsetsCompat.Type.systemBars() or
          WindowInsetsCompat.Type.displayCutout() or
          WindowInsetsCompat.Type.ime()
      )
      v.setPadding(bars.left, bars.top, bars.right, bars.bottom)
      WindowInsetsCompat.CONSUMED
    }
    ViewCompat.requestApplyInsets(content)
  }

  @SuppressLint("JavascriptInterface")
  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    webView.addJavascriptInterface(
      StoragePermissionInterface(storagePermissionHelper, webView),
      "AndroidStoragePermission"
    )
    webView.addJavascriptInterface(ChromeInterface(this), "AndroidChrome")
  }
}

class ChromeInterface(private val activity: AppCompatActivity) {
  // Paint the area behind the status and gesture bars with the theme background and pick
  // light/dark bar icons to match. `lightTheme` = the theme is light, so icons go dark.
  @JavascriptInterface
  fun setBars(hex: String, lightTheme: Boolean) {
    val color = try { Color.parseColor(hex) } catch (e: Exception) { return }
    activity.runOnUiThread {
      activity.window.decorView.setBackgroundColor(color)
      val c = WindowCompat.getInsetsController(activity.window, activity.window.decorView)
      c.isAppearanceLightStatusBars = lightTheme
      c.isAppearanceLightNavigationBars = lightTheme
    }
  }

  // A reference's web link (htmlRef, links.json url) opens in the phone's browser, not the WebView.
  @JavascriptInterface
  fun openUrl(url: String) {
    if (!url.startsWith("http://") && !url.startsWith("https://")) return
    activity.runOnUiThread {
      try {
        activity.startActivity(android.content.Intent(android.content.Intent.ACTION_VIEW, android.net.Uri.parse(url)))
      } catch (_: Exception) {}
    }
  }
}
