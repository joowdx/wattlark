package app.wattlark.attendant.ui.lock

import androidx.activity.compose.BackHandler
import androidx.activity.compose.LocalActivity
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.R
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.ui.components.FormScreen
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.WayBack
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.signin.PasswordField
import app.wattlark.attendant.ui.signin.SignInProblemText
import app.wattlark.attendant.ui.signin.SignInScreen
import app.wattlark.attendant.ui.signin.SignInViewModel
import app.wattlark.attendant.ui.theme.HeaderColors

private enum class Way { Pin, Password, SomeoneElse }

/** In place of the shop while the app is locked: it tells who is signed in and nothing else (013 FR-026). */
@Composable
fun LockScreen(container: AppContainer, attendant: Ref) {
    var way by rememberSaveable { mutableStateOf(Way.Pin) }
    val toPin = { way = Way.Pin }
    when (way) {
        Way.Pin -> PinWay(
            viewModel(key = "pin ${attendant.id}") { LockViewModel(container, attendant.id) },
            attendant.name,
            onPassword = { way = Way.Password },
            onSomeoneElse = { way = Way.SomeoneElse },
        )
        Way.Password -> PasswordWay(
            viewModel(key = "password ${attendant.id}") { SignInViewModel(container, container.session.active?.username) },
            attendant.name,
            onBack = toPin,
        )
        Way.SomeoneElse -> SignInScreen(
            viewModel(key = "someone else") { SignInViewModel(container) },
            reason = null,
            onBack = toPin,
        )
    }
}

/** What Back does where there is nothing to go back to. */
@Composable
internal fun leavesTheApp(): () -> Unit {
    val activity = LocalActivity.current
    return { activity?.moveTaskToBack(true) }
}

@Composable
private fun PinWay(viewModel: LockViewModel, name: String, onPassword: () -> Unit, onSomeoneElse: () -> Unit) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    BackHandler(onBack = leavesTheApp())
    FormScreen(HeaderColors.Neutral) {
        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(16.dp),
            modifier = Modifier.fillMaxWidth(),
        ) {
            Who(name)
            if (state.takesPin) {
                Text(stringResource(R.string.pin_type), style = MaterialTheme.typography.bodyLarge)
                PinPad(state.typed, state.busy, state.problem, viewModel::digit, viewModel::delete)
            } else {
                state.problem?.let { PinProblemText(it) }
            }
            OutlinedPill(stringResource(R.string.lock_use_password), onPassword)
            OutlinedPill(stringResource(R.string.lock_someone_else), onSomeoneElse)
        }
    }
}

@Composable
private fun PasswordWay(viewModel: SignInViewModel, name: String, onBack: () -> Unit) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    FormScreen(HeaderColors.Neutral) {
        Column(verticalArrangement = Arrangement.spacedBy(16.dp)) {
            WayBack(stringResource(R.string.lock_back), enabled = !state.busy) {
                viewModel.startAgain()
                onBack()
            }
            Column(
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(16.dp),
                modifier = Modifier.fillMaxWidth(),
            ) { Who(name) }
            PasswordField(state, viewModel)
            state.problem?.let { SignInProblemText(it, viewModel::openUpdate) }
            WideButton(
                stringResource(R.string.lock_unlock),
                viewModel::signIn,
                enabled = state.password.isNotEmpty(),
                busy = state.busy,
            )
        }
    }
}

@Composable
private fun Who(name: String) {
    Box(
        contentAlignment = Alignment.Center,
        modifier = Modifier.size(72.dp).background(MaterialTheme.colorScheme.primary, CircleShape),
    ) {
        Text(
            name.take(1).uppercase(),
            style = MaterialTheme.typography.headlineMedium,
            color = MaterialTheme.colorScheme.onPrimary,
            softWrap = false,
            modifier = Modifier.clearAndSetSemantics {},
        )
    }
    Text(name, style = MaterialTheme.typography.headlineMedium, modifier = Modifier.semantics { heading() })
}
