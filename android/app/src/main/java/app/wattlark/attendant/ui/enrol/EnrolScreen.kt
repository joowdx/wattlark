package app.wattlark.attendant.ui.enrol

import android.Manifest
import android.content.pm.PackageManager
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.R
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.ui.components.BusyIndicator
import app.wattlark.attendant.ui.components.FormField
import app.wattlark.attendant.ui.components.FormScreen
import app.wattlark.attendant.ui.components.NoticeText
import app.wattlark.attendant.ui.components.OutdatedText
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.Panel
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.StillKeptText
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.components.throttledText
import app.wattlark.attendant.ui.theme.HeaderColors

/** Enrolment (AS7-1): scan the owner's QR code, or type the address and code and confirm the key. */
@Composable
fun EnrolScreen(viewModel: EnrolViewModel, reason: ErrorCode?) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val stillKept by viewModel.stillKept.collectAsStateWithLifecycle()
    FormScreen(HeaderColors.Neutral) {
        Column(verticalArrangement = Arrangement.spacedBy(16.dp)) {
            Text(
                stringResource(R.string.enrol_title),
                style = MaterialTheme.typography.displaySmall,
                modifier = Modifier.semantics { heading() },
            )
            reasonText(reason)?.let { Panel { NoticeText(it) } }
            if (stillKept > 0) Panel { StillKeptText(stillKept) }
            when (state.mode) {
                EnrolMode.Scan -> ScanStep(state, viewModel)
                EnrolMode.Type -> TypeStep(state, viewModel)
                EnrolMode.Confirm -> ConfirmStep(state, viewModel)
            }
        }
    }
}

/** What went wrong, right above the button that tries again. */
@Composable
private fun Problem(problem: EnrolProblem?, onUpdate: () -> Unit) = problem?.let {
    Panel { if (it == EnrolProblem.Outdated) OutdatedText(onUpdate) else ProblemText(problemText(it)) }
}

@Composable
private fun ScanStep(state: EnrolState, viewModel: EnrolViewModel) {
    val context = LocalContext.current
    var granted by remember {
        mutableStateOf(ContextCompat.checkSelfPermission(context, Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED)
    }
    val permission = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { allowed ->
        granted = allowed
        if (!allowed) viewModel.typeInstead(cameraUnavailable = true)
    }
    LaunchedEffect(Unit) { if (!granted) permission.launch(Manifest.permission.CAMERA) }

    Text(stringResource(R.string.enrol_scan_hint), style = MaterialTheme.typography.bodyLarge)
    if (granted) {
        QrScanner(
            onScanned = viewModel::scanned,
            onUnavailable = { viewModel.typeInstead(cameraUnavailable = true) },
            modifier = Modifier
                .fillMaxWidth()
                .aspectRatio(1f)
                .clip(MaterialTheme.shapes.medium),
        )
    }
    Problem(state.problem, viewModel::openUpdate)
    if (state.busy) BusyIndicator()
    if (state.problem != null && !state.busy) WideButton(stringResource(R.string.enrol_scan_again), viewModel::scanAgain)
    OutlinedPill(stringResource(R.string.enrol_type_instead), { viewModel.typeInstead() }, Modifier.fillMaxWidth())
}

@Composable
private fun TypeStep(state: EnrolState, viewModel: EnrolViewModel) {
    FormField(
        value = state.address,
        onValueChange = viewModel::addressChanged,
        label = stringResource(R.string.enrol_address_label),
        hint = stringResource(R.string.enrol_address_hint),
        enabled = !state.busy,
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri, imeAction = ImeAction.Next),
    )
    FormField(
        value = state.code,
        onValueChange = viewModel::codeChanged,
        label = stringResource(R.string.enrol_code_label),
        hint = stringResource(R.string.enrol_code_hint),
        enabled = !state.busy,
        keyboardOptions = KeyboardOptions(
            capitalization = KeyboardCapitalization.Characters,
            autoCorrectEnabled = false,
            imeAction = ImeAction.Done,
        ),
    )
    Problem(state.problem, viewModel::openUpdate)
    WideButton(stringResource(R.string.enrol_next), viewModel::checkServer, busy = state.busy)
    OutlinedPill(stringResource(R.string.enrol_scan_instead), viewModel::scanInstead, Modifier.fillMaxWidth(), enabled = !state.busy)
}

@Composable
private fun ConfirmStep(state: EnrolState, viewModel: EnrolViewModel) {
    Text(stringResource(R.string.enrol_confirm_title), style = MaterialTheme.typography.titleLarge)
    Text(stringResource(R.string.enrol_confirm_hint), style = MaterialTheme.typography.bodyLarge)
    Panel { Fingerprint(state.fingerprint) }
    Problem(state.problem, viewModel::openUpdate)
    WideButton(stringResource(R.string.enrol_confirm_matches), viewModel::fingerprintMatches, busy = state.busy)
    OutlinedPill(
        stringResource(R.string.enrol_confirm_differs),
        viewModel::fingerprintDiffers,
        Modifier.fillMaxWidth(),
        enabled = !state.busy,
    )
}

/** Groups of four, up to four to a row (fewer at large font sizes), read out group by group. */
@Composable
private fun Fingerprint(groups: List<String>) {
    val spoken = stringResource(R.string.enrol_fingerprint_description, groups.joinToString(", "))
    FlowRow(
        horizontalArrangement = Arrangement.spacedBy(16.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
        maxItemsInEachRow = 4,
        modifier = Modifier
            .fillMaxWidth()
            .clearAndSetSemantics { contentDescription = spoken },
    ) {
        groups.forEach { group ->
            Text(group, style = MaterialTheme.typography.titleLarge.copy(fontFamily = FontFamily.Monospace))
        }
    }
}

@Composable
private fun reasonText(reason: ErrorCode?): String? = when (reason) {
    ErrorCode.Revoked -> stringResource(R.string.enrol_reason_revoked)
    ErrorCode.NotEnrolled -> stringResource(R.string.enrol_reason_not_enrolled)
    else -> null
}

@Composable
private fun problemText(problem: EnrolProblem): String = when (problem) {
    EnrolProblem.NotAnEnrolCode -> stringResource(R.string.enrol_problem_not_an_enrol_code)
    EnrolProblem.NoCamera -> stringResource(R.string.enrol_problem_no_camera)
    EnrolProblem.BadAddress -> stringResource(R.string.enrol_problem_bad_address)
    EnrolProblem.MissingCode -> stringResource(R.string.enrol_problem_missing_code)
    EnrolProblem.FingerprintDiffers -> stringResource(R.string.enrol_problem_fingerprint_differs)
    EnrolProblem.CodeUsed -> stringResource(R.string.enrol_problem_code_used)
    EnrolProblem.CodeNotValid -> stringResource(R.string.enrol_problem_code_not_valid)
    is EnrolProblem.Throttled -> throttledText(problem.retryAfterSeconds)
    EnrolProblem.TabletFull -> stringResource(R.string.enrol_problem_tablet_full)
    EnrolProblem.Untrusted -> stringResource(R.string.enrol_problem_untrusted)
    EnrolProblem.Unreachable -> stringResource(R.string.problem_unreachable)
    EnrolProblem.Outdated -> stringResource(R.string.problem_outdated)
    is EnrolProblem.Refused -> problem.message ?: stringResource(R.string.problem_refused)
}
