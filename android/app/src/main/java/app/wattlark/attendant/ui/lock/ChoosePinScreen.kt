package app.wattlark.attendant.ui.lock

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.components.FormScreen
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.HeaderColors

/** A PIN for this tablet, typed twice; a change asks for the current one first (013 AS7-1, AS7-10). */
@Composable
fun ChoosePinScreen(viewModel: ChoosePinViewModel) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val leave = leavesTheApp()
    BackHandler { if (state.canCancel) viewModel.cancel() else leave() }
    FormScreen(HeaderColors.Neutral) {
        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(16.dp),
            modifier = Modifier.fillMaxWidth(),
        ) {
            Text(
                stringResource(state.step.title),
                style = MaterialTheme.typography.headlineMedium,
                textAlign = TextAlign.Center,
                modifier = Modifier.semantics { heading() },
            )
            if (state.step == PinStep.Choose) {
                Text(
                    stringResource(R.string.pin_choose_message),
                    style = MaterialTheme.typography.bodyLarge,
                    color = AppColors.SecondaryText,
                    textAlign = TextAlign.Center,
                )
            }
            PinPad(state.typed, state.busy, state.problem, viewModel::digit, viewModel::delete)
            if (state.canCancel) OutlinedPill(stringResource(R.string.confirm_sheet_cancel), viewModel::cancel)
        }
    }
}

private val PinStep.title: Int
    get() = when (this) {
        PinStep.Current -> R.string.pin_current
        PinStep.Choose -> R.string.pin_choose
        PinStep.Again -> R.string.pin_again
    }
