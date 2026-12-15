package app.wattlark.attendant

import android.os.Bundle
import android.view.MotionEvent
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import app.wattlark.attendant.ui.theme.AttendantTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val container = (application as AttendantApplication).container
        setContent {
            AttendantTheme {
                AttendantApp(container)
            }
        }
    }

    override fun dispatchTouchEvent(event: MotionEvent): Boolean {
        (application as AttendantApplication).container.session.touch()
        return super.dispatchTouchEvent(event)
    }
}
