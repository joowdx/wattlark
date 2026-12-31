package app.wattlark.attendant.ui.update

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.lifecycle.compose.LifecycleResumeEffect
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.ui.lock.WindowUse

/** App update over everything, in a window of its own: also over a sheet, the lock and sign-in. */
@Composable
fun AppUpdateHost(container: AppContainer) {
    val update = container.update
    val isOpen by update.isOpen.collectAsStateWithLifecycle()
    LifecycleResumeEffect(update) {
        update.cameBack()
        onPauseOrDispose { update.leftApp() }
    }
    if (isOpen) {
        Dialog(update::close, DialogProperties(usePlatformDefaultWidth = false, decorFitsSystemWindows = false)) {
            WindowUse()
            Surface(modifier = Modifier.fillMaxSize()) { AppUpdateScreen(container) }
        }
    }
}
