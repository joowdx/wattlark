package app.wattlark.attendant.ui.settings

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.R
import app.wattlark.attendant.session.Gate
import app.wattlark.attendant.ui.components.MenuRow
import app.wattlark.attendant.ui.components.PageHead
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.topInset
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.Highlight
import kotlinx.coroutines.launch

/** How this device looks and locks, and which versions it and its server are (031). */
@Composable
fun SettingsScreen(container: AppContainer, onBack: () -> Unit) {
    val highlight by container.displayStore.highlight.collectAsStateWithLifecycle(Highlight.Green)
    var choosing by rememberSaveable { mutableStateOf(false) }
    val scope = rememberCoroutineScope()
    Column(modifier = Modifier.fillMaxSize().topInset().verticalScroll(rememberScrollState())) {
        PageHead(stringResource(R.string.account_settings), stringResource(R.string.settings_back), onBack)
        Group(R.string.settings_appearance)
        MenuRow(R.drawable.ic_highlight, stringResource(R.string.settings_highlight), stringResource(highlight.label)) { choosing = true }
        GroupEnd()
        Group(R.string.settings_security)
        MenuRow(R.drawable.ic_pin, stringResource(R.string.settings_change_pin)) { container.session.move(to = Gate.ChangingPin) }
        GroupEnd()
        Group(R.string.settings_about)
        About(container)
    }
    if (choosing) {
        HighlightSheet(highlight, onHighlight = { scope.launch { container.displayStore.choose(it) } }, onDismiss = { choosing = false })
    }
}

@Composable
private fun About(container: AppContainer) {
    val update = container.update
    val ready by update.ready.collectAsStateWithLifecycle(null)
    val server by update.serverVersion.collectAsStateWithLifecycle(null)
    val version = update.version.name
    val offered = ready?.let { stringResource(R.string.update_row_available, it.version.name) }
    val isNewest = stringResource(R.string.update_row_none).takeIf { server == version }
    MenuRow(R.drawable.ic_download, stringResource(R.string.update_title), offered ?: isNewest, updateReady = ready != null) { update.open() }
    MenuRow(R.drawable.ic_info, stringResource(R.string.settings_app_version), version)
    MenuRow(R.drawable.ic_server, stringResource(R.string.settings_server_version), server ?: stringResource(R.string.settings_not_known))
}

@Composable
private fun Group(@StringRes title: Int) = Text(
    stringResource(title),
    style = MaterialTheme.typography.labelLarge,
    color = MaterialTheme.colorScheme.primary,
    modifier = Modifier.padding(horizontal = ScreenMargin).padding(top = 18.dp, bottom = 4.dp).semantics { heading() },
)

@Composable
private fun GroupEnd() = HorizontalDivider(color = AppColors.Divider, modifier = Modifier.padding(top = 8.dp))
