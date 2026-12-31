package app.wattlark.attendant.ui.signin

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentHeight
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
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentType
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.R
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.device.EnrolledPhone
import app.wattlark.attendant.ui.components.ConfirmSheet
import app.wattlark.attendant.ui.components.FormField
import app.wattlark.attendant.ui.components.FormWidth
import app.wattlark.attendant.ui.components.NoticeText
import app.wattlark.attendant.ui.components.OutdatedText
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.ShopMark
import app.wattlark.attendant.ui.components.ShopPicture
import app.wattlark.attendant.ui.components.StillKeptText
import app.wattlark.attendant.ui.components.WattlarkMark
import app.wattlark.attendant.ui.components.WayBack
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.components.formWidth
import app.wattlark.attendant.ui.components.rememberShopPicture
import app.wattlark.attendant.ui.components.sideAndBottomInset
import app.wattlark.attendant.ui.components.throttledText
import app.wattlark.attendant.ui.components.topInset
import app.wattlark.attendant.ui.components.waitText
import app.wattlark.attendant.ui.offline.WithOfflineBar
import app.wattlark.attendant.ui.theme.AppColors

/** Up to here the wall of pictures is above the form, and beside it on a wider screen, as on the website. */
private val OneColumnWidth = 820.dp

/** Of the screen's height, for the wall above the form. */
private const val WALL_SHARE = 0.34f

/**
 * Attendant sign-in on an enrolled phone (AS1-1, AS7-2..4); [reason] is why the last session ended.
 * [onBack] leads back to the lock of the attendant who is still signed in (013 AS7-6).
 */
@Composable
fun SignInScreen(viewModel: SignInViewModel, reason: ErrorCode?, onBack: (() -> Unit)? = null) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val place by viewModel.place.collectAsStateWithLifecycle()
    val stillKept by viewModel.stillKept.collectAsStateWithLifecycle()
    val updateReady by viewModel.updateReady.collectAsStateWithLifecycle()
    BoxWithConstraints {
        val beside = maxWidth > OneColumnWidth
        val screenHeight = maxHeight
        val form: @Composable (Modifier) -> Unit = { Form(state, place, reason, stillKept, viewModel, it) }
        val version: @Composable () -> Unit = { VersionLine(viewModel.version, updateReady, viewModel::openUpdate) }
        WithOfflineBar(modifier = Modifier.sideAndBottomInset()) {
            if (beside) BesideTheWall(screenHeight, form, version) else UnderTheWall(screenHeight * WALL_SHARE, form, version)
            onBack?.let {
                WayBack(stringResource(R.string.lock_back), Modifier.topInset().padding(8.dp), enabled = !state.busy) {
                    viewModel.startAgain()
                    it()
                }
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

/** [screenHeight] is without a keyboard, which covers the wall and does not make it smaller. */
@Composable
private fun BesideTheWall(screenHeight: Dp, form: @Composable (Modifier) -> Unit, version: @Composable () -> Unit) = Row {
    Box(Modifier.weight(1.2f).fillMaxHeight().clipToBounds().wrapContentHeight(Alignment.Top, unbounded = true)) {
        PictureWall(WallFade.ToTheRight, Modifier.fillMaxWidth().height(screenHeight))
    }
    OverTheVersion(version, Modifier.weight(1f)) {
        Spacer(Modifier)
        form(Modifier.topInset().widthIn(max = FormWidth).padding(32.dp))
    }
}

@Composable
private fun UnderTheWall(wallHeight: Dp, form: @Composable (Modifier) -> Unit, version: @Composable () -> Unit) = OverTheVersion(version) {
    Column {
        PictureWall(WallFade.Down, Modifier.fillMaxWidth().height(wallHeight))
        form(Modifier.formWidth().padding(ScreenMargin))
    }
}

/** [content] and the version at the bottom edge, or below the fold where there is no room for both. */
@Composable
private fun OverTheVersion(version: @Composable () -> Unit, modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) = BoxWithConstraints(modifier) {
    val room = maxHeight
    Column(
        verticalArrangement = Arrangement.SpaceBetween,
        modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState()).heightIn(min = room),
    ) {
        content()
        version()
    }
}

/** Opens App update also where nobody can sign in. */
@Composable
private fun VersionLine(version: String, updateReady: Boolean, onOpen: () -> Unit) = Box(
    contentAlignment = Alignment.Center,
    modifier = Modifier
        .fillMaxWidth()
        .clickable(onClickLabel = stringResource(R.string.update_title), role = Role.Button, onClick = onOpen)
        .heightIn(min = 48.dp)
        .padding(horizontal = ScreenMargin, vertical = 4.dp),
) {
    Text(
        stringResource(if (updateReady) R.string.update_version_ready else R.string.update_version, version),
        style = MaterialTheme.typography.bodySmall,
        color = AppColors.SecondaryText,
        textAlign = TextAlign.Center,
    )
}

@Composable
private fun Form(state: SignInState, place: SignInPlace?, reason: ErrorCode?, stillKept: Int, viewModel: SignInViewModel, modifier: Modifier) {
    val icon = rememberShopPicture(place?.icon)
    Column(verticalArrangement = Arrangement.spacedBy(16.dp), modifier = modifier) {
        place?.let { Brand(it.phone.shop.name, icon) }
        Text(
            stringResource(R.string.signin_title),
            style = MaterialTheme.typography.displaySmall,
            modifier = Modifier.semantics { heading() },
        )
        place?.let { Place(it.phone, named = icon != null) }
        reasonText(reason)?.let { NoticeText(it) }
        if (stillKept > 0) StillKeptText(stillKept)
        Fields(state, viewModel)
        state.problem?.let { SignInProblemText(it, viewModel::openUpdate) }
        WideButton(
            stringResource(R.string.signin_submit),
            viewModel::signIn,
            enabled = state.username.isNotBlank() && state.password.isNotEmpty(),
            busy = state.busy,
        )
        if (icon != null) MadeWith()
    }
}

/** The shop once it has an icon, and Wattlark until then. */
@Composable
private fun Brand(shop: String, icon: ShopPicture?) = Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(if (icon == null) 8.dp else 14.dp)) {
    if (icon == null) {
        WattlarkMark(28.dp)
        Text(stringResource(R.string.wattlark), style = MaterialTheme.typography.titleSmall)
    } else {
        ShopMark(icon, side = 64.dp, corner = 16.dp)
        Text(shop, style = MaterialTheme.typography.titleLarge)
    }
}

/** The shop is left out when it is [named] above. */
@Composable
private fun Place(phone: EnrolledPhone, named: Boolean) = Text(
    if (named) phone.name else stringResource(R.string.signin_phone, phone.shop.name, phone.name),
    style = MaterialTheme.typography.bodyLarge,
    color = AppColors.SecondaryText,
)

/** Wattlark as the maker of the app, where the shop's icon took the place of its mark. */
@Composable
private fun MadeWith() = Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
    WattlarkMark(20.dp)
    Text(stringResource(R.string.wattlark), style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText)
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
internal fun SignInProblemText(problem: SignInProblem, onUpdate: () -> Unit) =
    if (problem == SignInProblem.Outdated) OutdatedText(onUpdate)
    else ProblemText(problemText(problem), spoken = problem !is SignInProblem.Wait || problem.left == problem.of)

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
