package app.wattlark.attendant.ui.signin

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.autofill.ContentType
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentType
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.R
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.ui.components.ConfirmSheet
import app.wattlark.attendant.ui.components.FormField
import app.wattlark.attendant.ui.components.NoticeText
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.ShopMark
import app.wattlark.attendant.ui.components.StillKeptText
import app.wattlark.attendant.ui.components.WayBack
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.components.rememberShopPicture
import app.wattlark.attendant.ui.components.sideAndBottomInset
import app.wattlark.attendant.ui.components.throttledText
import app.wattlark.attendant.ui.components.topInset
import app.wattlark.attendant.ui.components.waitText
import app.wattlark.attendant.ui.offline.WithOfflineBar
import app.wattlark.attendant.ui.theme.AppColors

/**
 * Attendant sign-in on an enrolled phone (AS1-1, AS7-2..4); [reason] is why the last session ended.
 * [onBack] leads back to the lock of the attendant who is still signed in (013 AS7-6).
 */
@Composable
fun SignInScreen(viewModel: SignInViewModel, reason: ErrorCode?, onBack: (() -> Unit)? = null) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val place by viewModel.place.collectAsStateWithLifecycle()
    val stillKept by viewModel.stillKept.collectAsStateWithLifecycle()
    WithOfflineBar(modifier = Modifier.sideAndBottomInset()) {
        Form(state, place, reason, stillKept, viewModel)
        onBack?.let {
            WayBack(stringResource(R.string.lock_back), Modifier.topInset().padding(8.dp), enabled = !state.busy) {
                viewModel.startAgain()
                it()
            }
        }
    }
    state.clearsSaleOf?.let { ClearSaleSheet(it, viewModel) }
}

@Composable
private fun ClearSaleSheet(name: String, viewModel: SignInViewModel) = ConfirmSheet(
    title = stringResource(R.string.lock_clear_sale, name),
    confirmLabel = stringResource(R.string.lock_clear_and_sign_in),
    onConfirm = { viewModel.clearSale() },
    onDismiss = viewModel::keepSale,
    cancelLabel = stringResource(R.string.lock_keep_sale),
)

@Composable
private fun Form(state: SignInState, place: SignInPlace?, reason: ErrorCode?, stillKept: Int, viewModel: SignInViewModel) {
    Box(modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState())) {
        Collage()
        Column(
            verticalArrangement = Arrangement.spacedBy(16.dp),
            modifier = Modifier.padding(horizontal = ScreenMargin).padding(top = CollageHeight - 56.dp, bottom = 12.dp),
        ) {
            Text(
                stringResource(R.string.signin_title),
                style = MaterialTheme.typography.displaySmall,
                modifier = Modifier.semantics { heading() },
            )
            place?.let { Place(it) }
            reasonText(reason)?.let { NoticeText(it) }
            if (stillKept > 0) StillKeptText(stillKept)
            Fields(state, viewModel)
            state.problem?.let { SignInProblemText(it) }
            WideButton(
                stringResource(R.string.signin_submit),
                viewModel::signIn,
                enabled = state.username.isNotBlank() && state.password.isNotEmpty(),
                busy = state.busy,
            )
        }
    }
}

@Composable
private fun Place(place: SignInPlace) = Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
    rememberShopPicture(place.icon)?.let { ShopMark(it) }
    Text(
        stringResource(R.string.signin_phone, place.phone.shop.name, place.phone.name),
        style = MaterialTheme.typography.bodyLarge,
        color = AppColors.SecondaryText,
    )
}

@Composable
private fun Fields(state: SignInState, viewModel: SignInViewModel) {
    FormField(
        value = state.username,
        onValueChange = viewModel::usernameChanged,
        label = stringResource(R.string.signin_username),
        enabled = !state.busy,
        keyboardOptions = KeyboardOptions(autoCorrectEnabled = false, imeAction = ImeAction.Next),
        modifier = Modifier.semantics { contentType = ContentType.Username },
    )
    PasswordField(state, viewModel)
}

@Composable
internal fun PasswordField(state: SignInState, viewModel: SignInViewModel) {
    FormField(
        value = state.password,
        onValueChange = viewModel::passwordChanged,
        label = stringResource(R.string.signin_password),
        enabled = !state.busy,
        visualTransformation = PasswordVisualTransformation(),
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password, imeAction = ImeAction.Done),
        keyboardActions = KeyboardActions(onDone = { viewModel.signIn() }),
        modifier = Modifier.semantics { contentType = ContentType.Password },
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
internal fun SignInProblemText(problem: SignInProblem) =
    ProblemText(problemText(problem), spoken = problem !is SignInProblem.Wait || problem.left == problem.of)

@Composable
private fun problemText(problem: SignInProblem): String = when (problem) {
    SignInProblem.OwnerAccount -> stringResource(R.string.signin_problem_owner_account)
    SignInProblem.WrongShop -> stringResource(R.string.signin_problem_wrong_shop)
    is SignInProblem.Throttled -> throttledText(problem.retryAfterSeconds)
    is SignInProblem.Refused -> problem.message ?: stringResource(R.string.signin_problem_refused)
    SignInProblem.WrongPassword -> stringResource(R.string.signin_problem_wrong_password)
    SignInProblem.FirstNeedsServer -> stringResource(R.string.signin_problem_first_needs_server)
    is SignInProblem.Wait -> waitText(problem.left)
    SignInProblem.TabletFull -> stringResource(R.string.signin_problem_tablet_full)
    SignInProblem.Untrusted -> stringResource(R.string.signin_problem_untrusted)
    SignInProblem.Unreachable -> stringResource(R.string.problem_unreachable)
    SignInProblem.Outdated -> stringResource(R.string.problem_outdated)
}
