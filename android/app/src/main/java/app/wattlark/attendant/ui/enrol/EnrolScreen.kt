package app.wattlark.attendant.ui.enrol

import android.Manifest
import android.content.pm.PackageManager
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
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
import app.wattlark.attendant.ui.components.NoticeText
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.throttledText
import app.wattlark.attendant.ui.theme.PillShape

/** Enrolment (AS7-1): scan the owner's QR code, or type the address and code and confirm the key. */
@Composable
fun EnrolScreen(viewModel: EnrolViewModel, reason: ErrorCode?) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    Column(
        modifier = Modifier
            .fillMaxSize()
            .safeDrawingPadding()
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Text(stringResource(R.string.enrol_title), style = MaterialTheme.typography.displaySmall)
        reasonText(reason)?.let { NoticeText(it) }
        when (state.mode) {
            EnrolMode.Scan -> ScanStep(state, viewModel)
            EnrolMode.Type -> TypeStep(state, viewModel)
            EnrolMode.Confirm -> ConfirmStep(state, viewModel)
        }
        state.problem?.let { ProblemText(problemText(it)) }
        if (state.busy) BusyIndicator(modifier = Modifier.align(Alignment.CenterHorizontally))
    }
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
    if (state.problem != null && !state.busy) {
        PillButton(stringResource(R.string.enrol_scan_again), onClick = viewModel::scanAgain)
    }
    TextButton(onClick = { viewModel.typeInstead() }, modifier = Modifier.heightIn(min = 48.dp)) {
        Text(stringResource(R.string.enrol_type_instead))
    }
}

@Composable
private fun TypeStep(state: EnrolState, viewModel: EnrolViewModel) {
    OutlinedTextField(
        value = state.address,
        onValueChange = viewModel::addressChanged,
        label = { Text(stringResource(R.string.enrol_address_label)) },
        placeholder = { Text(stringResource(R.string.enrol_address_hint)) },
        singleLine = true,
        enabled = !state.busy,
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri, imeAction = ImeAction.Next),
        modifier = Modifier.fillMaxWidth(),
    )
    OutlinedTextField(
        value = state.code,
        onValueChange = viewModel::codeChanged,
        label = { Text(stringResource(R.string.enrol_code_label)) },
        placeholder = { Text(stringResource(R.string.enrol_code_hint)) },
        singleLine = true,
        enabled = !state.busy,
        keyboardOptions = KeyboardOptions(
            capitalization = KeyboardCapitalization.Characters,
            autoCorrectEnabled = false,
            imeAction = ImeAction.Done,
        ),
        modifier = Modifier.fillMaxWidth(),
    )
    PillButton(stringResource(R.string.enrol_next), onClick = viewModel::checkServer, enabled = !state.busy)
    TextButton(onClick = viewModel::scanInstead, enabled = !state.busy, modifier = Modifier.heightIn(min = 48.dp)) {
        Text(stringResource(R.string.enrol_scan_instead))
    }
}

@Composable
private fun ConfirmStep(state: EnrolState, viewModel: EnrolViewModel) {
    Text(stringResource(R.string.enrol_confirm_title), style = MaterialTheme.typography.titleLarge)
    Text(stringResource(R.string.enrol_confirm_hint), style = MaterialTheme.typography.bodyLarge)
    Fingerprint(state.fingerprint)
    PillButton(stringResource(R.string.enrol_confirm_matches), onClick = viewModel::fingerprintMatches, enabled = !state.busy)
    OutlinedButton(
        onClick = viewModel::fingerprintDiffers,
        enabled = !state.busy,
        shape = PillShape,
        modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
    ) {
        Text(stringResource(R.string.enrol_confirm_differs))
    }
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
private fun PillButton(label: String, onClick: () -> Unit, enabled: Boolean = true) {
    Button(
        onClick = onClick,
        enabled = enabled,
        shape = PillShape,
        modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
    ) {
        Text(label)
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
    EnrolProblem.Untrusted -> stringResource(R.string.enrol_problem_untrusted)
    EnrolProblem.Unreachable -> stringResource(R.string.problem_unreachable)
    EnrolProblem.Outdated -> stringResource(R.string.problem_outdated)
    is EnrolProblem.Refused -> problem.message ?: stringResource(R.string.problem_refused)
}
