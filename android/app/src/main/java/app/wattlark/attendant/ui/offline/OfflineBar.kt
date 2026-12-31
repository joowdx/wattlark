package app.wattlark.attendant.ui.offline

import androidx.annotation.StringRes
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.core.updateTransition
import androidx.compose.animation.expandVertically
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.R
import app.wattlark.attendant.session.Gate
import app.wattlark.attendant.session.SessionState
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.theme.LocalMotionAllowed
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged

/** [onOpen] is null where the list of what waits cannot be opened, [onUpdate] leads on from an app that is too old. */
internal data class ShownBar(val state: OfflineBarState?, val onOpen: (() -> Unit)?, val onUpdate: () -> Unit = {})

internal val LocalOfflineBar = compositionLocalOf { ShownBar(state = null, onOpen = null) }

/** Tells every [OfflineBar] in [content] what to show, says each change once, and opens the list. */
@Composable
fun OfflineBarHost(container: AppContainer, content: @Composable () -> Unit) {
    val state by remember(container) { container.offlineBars() }.collectAsStateWithLifecycle(null)
    val session by container.session.state.collectAsStateWithLifecycle()
    val inTheShop = (session as? SessionState.Active)?.gate == Gate.Open
    var open by rememberSaveable { mutableStateOf(false) }
    val onOpen = remember { { open = true } }
    val onUpdate = remember(container) { { container.update.open() } }
    CompositionLocalProvider(LocalOfflineBar provides ShownBar(state, onOpen.takeIf { inTheShop }, onUpdate)) {
        Box {
            content()
            SpokenChanges(state)
        }
    }
    if (open && inTheShop) {
        CompositionLocalProvider(LocalOfflineBar provides ShownBar(state, onOpen = null, onUpdate)) {
            WaitingSheet(container, onDismiss = { open = false })
        }
    }
}

/** An app that is not enrolled has no server to miss. */
private fun AppContainer.offlineBars() = combine(deviceStore.server, contact.state, records.records) { server, state, records ->
    server?.let { offlineBar(state, records.size) }
}.distinctUntilChanged()

/** Apart from the bar itself, whose count changes without being spoken, and which may be shown twice. */
@Composable
private fun SpokenChanges(state: OfflineBarState?) {
    val now = state?.words()
    val words = remember(state?.message) { now }
    Box(
        Modifier.size(1.dp).semantics {
            liveRegion = LiveRegionMode.Polite
            words?.let { contentDescription = it }
        },
    )
}

/** [content] with the bar at its bottom edge, for a screen that has no tabs. */
@Composable
fun WithOfflineBar(modifier: Modifier = Modifier, content: @Composable BoxScope.() -> Unit) {
    Column(modifier = modifier.fillMaxSize()) {
        Box(modifier = Modifier.weight(1f).fillMaxWidth(), content = content)
        OfflineBar()
    }
}

/** One thin line that takes its room from what is above it, so it covers nothing. */
@Composable
fun OfflineBar() {
    val (state, onOpen, onUpdate) = LocalOfflineBar.current
    val moves = LocalMotionAllowed.current
    val change = updateTransition(state, label = "offline bar")
    change.AnimatedVisibility(
        visible = { it != null },
        enter = if (moves) expandVertically(tween(BAR_MS), Alignment.Top) else EnterTransition.None,
        exit = if (moves) shrinkVertically(tween(BAR_MS), Alignment.Top) else ExitTransition.None,
    ) {
        (change.targetState ?: change.currentState)?.let {
            if (it.message == BarMessage.TooOld) Line(it, R.string.update_open, onUpdate) else Line(it, R.string.bar_open, onOpen)
        }
    }
}

@Composable
private fun Line(state: OfflineBarState, @StringRes opens: Int, onOpen: (() -> Unit)?) {
    val (ground, text) = state.message.tone.colors(MaterialTheme.colorScheme)
    val openLabel = stringResource(opens)
    Box(
        contentAlignment = Alignment.Center,
        modifier = Modifier
            .fillMaxWidth()
            .background(ground)
            .then(onOpen?.let { Modifier.clickable(onClickLabel = openLabel, role = Role.Button, onClick = it) } ?: Modifier.semantics(mergeDescendants = true) {})
            .heightIn(min = 32.dp)
            .padding(horizontal = ScreenMargin, vertical = 4.dp),
    ) {
        Text(state.words(), style = MaterialTheme.typography.labelLarge, color = text, textAlign = TextAlign.Center)
    }
}

@Composable
private fun OfflineBarState.words(): String =
    message.counted?.takeIf { waiting > 0 }?.let { pluralStringResource(it, waiting, waiting) } ?: stringResource(message.alone)

private const val BAR_MS = 150
