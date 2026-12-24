package app.wattlark.attendant.ui.lock

import android.view.KeyEvent
import android.view.KeyboardShortcutGroup
import android.view.Menu
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.view.Window
import android.view.accessibility.AccessibilityEvent
import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.window.DialogWindowProvider

/** Told of every use of the app; false when the use came too late and is not for the screen. */
val LocalOnUse = staticCompositionLocalOf<() -> Boolean> { { true } }

/** Tells [LocalOnUse] of the use of the window that this is in. A sheet is a window of its own. */
@Composable
fun WindowUse() {
    val onUse = LocalOnUse.current
    val window = (LocalView.current.parent as? DialogWindowProvider)?.window ?: LocalActivity.current?.window ?: return
    DisposableEffect(window, onUse) {
        val before = window.callback
        window.callback = TouchesAndKeys(before, onUse)
        window.decorView.accessibilityDelegate = ScreenReaderPresses(onUse)
        onDispose {
            window.callback = before
            window.decorView.accessibilityDelegate = null
        }
    }
}

private class TouchesAndKeys(private val window: Window.Callback, private val onUse: () -> Boolean) : Window.Callback by window {
    override fun dispatchTouchEvent(event: MotionEvent) = !onUse() || window.dispatchTouchEvent(event)

    override fun dispatchKeyEvent(event: KeyEvent) = !onUse() || window.dispatchKeyEvent(event)

    // Java's default methods, which `by` leaves out.
    override fun onProvideKeyboardShortcuts(data: List<KeyboardShortcutGroup>, menu: Menu?, deviceId: Int) =
        window.onProvideKeyboardShortcuts(data, menu, deviceId)

    override fun onPointerCaptureChanged(hasCapture: Boolean) = window.onPointerCaptureChanged(hasCapture)
}

/** A screen reader or a switch acts on an element with neither a touch nor a key; this is what is left of it. */
private class ScreenReaderPresses(private val onUse: () -> Boolean) : View.AccessibilityDelegate() {
    override fun onRequestSendAccessibilityEvent(host: ViewGroup, child: View, event: AccessibilityEvent): Boolean {
        if (event.eventType in USE) onUse()
        return super.onRequestSendAccessibilityEvent(host, child, event)
    }

    private companion object {
        val USE = setOf(
            AccessibilityEvent.TYPE_VIEW_CLICKED,
            AccessibilityEvent.TYPE_VIEW_LONG_CLICKED,
            AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUSED,
            AccessibilityEvent.TYPE_VIEW_TEXT_CHANGED,
        )
    }
}
