package app.wattlark.attendant

import android.Manifest
import android.content.pm.PackageManager
import android.graphics.Color
import android.os.Build
import android.os.Bundle
import android.view.MotionEvent
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.getValue
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.lifecycleScope
import androidx.lifecycle.repeatOnLifecycle
import app.wattlark.attendant.contact.networkChanges
import app.wattlark.attendant.ui.theme.AttendantTheme
import app.wattlark.attendant.ui.theme.rememberMotionAllowed
import kotlinx.coroutines.launch

class MainActivity : ComponentActivity() {
    private val localNetwork = registerForActivityResult(ActivityResultContracts.RequestPermission()) {}

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val bars = SystemBarStyle.dark(Color.TRANSPARENT)
        enableEdgeToEdge(statusBarStyle = bars, navigationBarStyle = bars)
        hideFromRecents()
        askForLocalNetwork()
        val container = (application as AttendantApplication).container
        lifecycleScope.launch {
            repeatOnLifecycle(Lifecycle.State.STARTED) {
                container.lock.whenDue()
                launch { networkChanges(this@MainActivity).collect { container.contact.tryNow() } }
                container.keepContact()
            }
        }
        setContent {
            // Only the window's background shows until the highlight is read, a few milliseconds.
            val highlight by container.displayStore.highlight.collectAsStateWithLifecycle(null)
            highlight?.let {
                AttendantTheme(it, rememberMotionAllowed()) {
                    AttendantApp(container)
                }
            }
        }
    }

    /** The picture in the list of recent apps is from before the app locks, so it never shows the shop. */
    private fun hideFromRecents() {
        if (Build.VERSION.SDK_INT >= 33) setRecentsScreenshotEnabled(false)
        else window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
    }

    /** From Android 17 an app reaches no LAN address, so not the shop server, without this. */
    private fun askForLocalNetwork() {
        if (Build.VERSION.SDK_INT < 37) return
        if (checkSelfPermission(Manifest.permission.ACCESS_LOCAL_NETWORK) == PackageManager.PERMISSION_GRANTED) return
        localNetwork.launch(Manifest.permission.ACCESS_LOCAL_NETWORK)
    }

    override fun dispatchTouchEvent(event: MotionEvent): Boolean {
        val inTime = (application as AttendantApplication).container.lock.touched()
        return !inTime || super.dispatchTouchEvent(event)
    }
}
