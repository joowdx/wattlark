package app.wattlark.attendant.ui.signin

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.autofill.ContentType
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentType
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.R
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.ui.components.BusyIndicator
import app.wattlark.attendant.ui.components.NoticeText
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.throttledText
import app.wattlark.attendant.ui.theme.PillShape

/** Attendant sign-in on an enrolled phone (AS1-1, AS7-2..4); [reason] is why the last session ended. */
@Composable
fun SignInScreen(viewModel: SignInViewModel, reason: ErrorCode?) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val phone by viewModel.phone.collectAsStateWithLifecycle()
    Column(
        modifier = Modifier
            .fillMaxSize()
            .safeDrawingPadding()
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Text(stringResource(R.string.signin_title), style = MaterialTheme.typography.displaySmall)
        phone?.let {
            Text(
                stringResource(R.string.signin_phone, it.shop.name, it.name),
                style = MaterialTheme.typography.bodyLarge,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        reasonText(reason)?.let { NoticeText(it) }
        Fields(state, viewModel)
        state.problem?.let { ProblemText(problemText(it)) }
        Button(
            onClick = viewModel::signIn,
            enabled = !state.busy && state.username.isNotBlank() && state.password.isNotEmpty(),
            shape = PillShape,
            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
        ) {
            Text(stringResource(R.string.signin_submit))
        }
        if (state.busy) BusyIndicator(modifier = Modifier.align(Alignment.CenterHorizontally))
    }
}

@Composable
private fun Fields(state: SignInState, viewModel: SignInViewModel) {
    OutlinedTextField(
        value = state.username,
        onValueChange = viewModel::usernameChanged,
        label = { Text(stringResource(R.string.signin_username)) },
        singleLine = true,
        enabled = !state.busy,
        keyboardOptions = KeyboardOptions(autoCorrectEnabled = false, imeAction = ImeAction.Next),
        modifier = Modifier.fillMaxWidth().semantics { contentType = ContentType.Username },
    )
    OutlinedTextField(
        value = state.password,
        onValueChange = viewModel::passwordChanged,
        label = { Text(stringResource(R.string.signin_password)) },
        singleLine = true,
        enabled = !state.busy,
        visualTransformation = PasswordVisualTransformation(),
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password, imeAction = ImeAction.Go),
        keyboardActions = KeyboardActions(onGo = { viewModel.signIn() }),
        modifier = Modifier.fillMaxWidth().semantics { contentType = ContentType.Password },
    )
}

@Composable
private fun reasonText(reason: ErrorCode?): String? = when (reason) {
    null -> null
    ErrorCode.Idle -> stringResource(R.string.signin_reason_idle)
    ErrorCode.SignedOut -> stringResource(R.string.signin_reason_signed_out)
    ErrorCode.ShiftClosed -> stringResource(R.string.signin_reason_shift_closed)
    ErrorCode.Disabled -> stringResource(R.string.signin_reason_disabled)
    ErrorCode.PasswordReset -> stringResource(R.string.signin_reason_password_reset)
    else -> stringResource(R.string.signin_reason_ended)
}

@Composable
private fun problemText(problem: SignInProblem): String = when (problem) {
    SignInProblem.OwnerAccount -> stringResource(R.string.signin_problem_owner_account)
    SignInProblem.WrongShop -> stringResource(R.string.signin_problem_wrong_shop)
    is SignInProblem.Throttled -> throttledText(problem.retryAfterSeconds)
    is SignInProblem.Refused -> problem.message ?: stringResource(R.string.signin_problem_refused)
    SignInProblem.Untrusted -> stringResource(R.string.signin_problem_untrusted)
    SignInProblem.Unreachable -> stringResource(R.string.problem_unreachable)
    SignInProblem.Outdated -> stringResource(R.string.problem_outdated)
}
