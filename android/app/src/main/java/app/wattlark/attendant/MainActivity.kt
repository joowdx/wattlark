package app.wattlark.attendant

import android.Manifest
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import android.view.MotionEvent
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import app.wattlark.attendant.ui.theme.AttendantTheme

class MainActivity : ComponentActivity() {
    private val localNetwork = registerForActivityResult(ActivityResultContracts.RequestPermission()) {}

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        askForLocalNetwork()
        val container = (application as AttendantApplication).container
        setContent {
            AttendantTheme {
                AttendantApp(container)
            }
        }
    }

    /** From Android 17 an app reaches no LAN address, so not the shop server, without this. */
    private fun askForLocalNetwork() {
        if (Build.VERSION.SDK_INT < 37) return
        if (checkSelfPermission(Manifest.permission.ACCESS_LOCAL_NETWORK) == PackageManager.PERMISSION_GRANTED) return
        localNetwork.launch(Manifest.permission.ACCESS_LOCAL_NETWORK)
    }

    override fun dispatchTouchEvent(event: MotionEvent): Boolean {
        (application as AttendantApplication).container.session.touch()
        return super.dispatchTouchEvent(event)
    }
}
