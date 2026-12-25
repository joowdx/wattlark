package app.wattlark.attendant.ui.home

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.R
import app.wattlark.attendant.session.Gate
import app.wattlark.attendant.session.SessionState
import app.wattlark.attendant.ui.components.AccountSheet
import app.wattlark.attendant.ui.components.ShopPicture
import app.wattlark.attendant.ui.theme.Highlight
import kotlinx.coroutines.launch

/** The account sheet with this phone's name, shop, stored highlight and lock. */
@Composable
fun HomeAccountSheet(container: AppContainer, icon: ShopPicture?, onSignOut: () -> Unit, onDismiss: () -> Unit) {
    val session by container.session.state.collectAsStateWithLifecycle()
    val phone by container.deviceStore.phone.collectAsStateWithLifecycle(null)
    val highlight by container.displayStore.highlight.collectAsStateWithLifecycle(Highlight.Green)
    val photosWaiting by container.photosWaiting.collectAsStateWithLifecycle(0)
    val scope = rememberCoroutineScope()
    AccountSheet(
        name = (session as? SessionState.Active)?.user?.name.orEmpty(),
        place = phone?.let { stringResource(R.string.signin_phone, it.name, it.shop.name) }.orEmpty(),
        icon = icon,
        photosWaiting = photosWaiting,
        highlight = highlight,
        onHighlight = { scope.launch { container.displayStore.choose(it) } },
        onLock = {
            onDismiss()
            container.lock.now()
        },
        onChangePin = {
            onDismiss()
            container.session.move(to = Gate.ChangingPin)
        },
        onSignOut = onSignOut,
        onDismiss = onDismiss,
    )
}
