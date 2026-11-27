package com.joverse.flownoter

import android.app.Application
import android.content.ContentValues
import android.os.Build
import android.provider.MediaStore
import android.util.Log

// Runs before any activity class loads, so it also catches failures in TauriActivity's static
// System.loadLibrary and anything in onCreate. No logcat in John's loop and no storage permission
// yet at first launch, so the trace goes to Download/ through MediaStore, which needs neither.
class FlownoterApp : Application() {
  override fun onCreate() {
    super.onCreate()
    val previous = Thread.getDefaultUncaughtExceptionHandler()
    Thread.setDefaultUncaughtExceptionHandler { thread, error ->
      writeToDownloads("flownoter JVM crash on " + thread.name + "\n" + Log.getStackTraceString(error))
      previous?.uncaughtException(thread, error)
    }
  }

  private fun writeToDownloads(text: String) {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) return
    try {
      val values = ContentValues().apply {
        put(MediaStore.Downloads.DISPLAY_NAME, "flownoter-crash-" + System.currentTimeMillis() + ".txt")
        put(MediaStore.Downloads.MIME_TYPE, "text/plain")
      }
      val uri = contentResolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values) ?: return
      contentResolver.openOutputStream(uri)?.use { it.write(text.toByteArray()) }
    } catch (_: Exception) {}
  }
}
