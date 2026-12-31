package app.wattlark.attendant.ui.update

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.PageHead
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.components.formWidth
import app.wattlark.attendant.ui.components.sideAndBottomInset
import app.wattlark.attendant.ui.components.topInset
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.update.AppUpdate
import app.wattlark.attendant.update.UpdateState
import app.wattlark.attendant.update.Verdict

private val PageWidth = 480.dp

/** The page App update: only a Ready verdict brings Install (031 contracts/app-ui.md). */
@Composable
fun AppUpdateScreen(container: AppContainer) {
    val update = container.update
    val state by update.state.collectAsStateWithLifecycle()
    val waiting by container.stillKept.collectAsStateWithLifecycle(0)
    val head = state.head()
    Column(modifier = Modifier.fillMaxSize().sideAndBottomInset().topInset()) {
        SpokenState(state, head.title)
        PageHead(stringResource(R.string.update_title), stringResource(R.string.update_back), update::close)
        Column(
            modifier = Modifier
                .weight(1f)
                .verticalScroll(rememberScrollState())
                .formWidth(PageWidth)
                .padding(horizontal = 20.dp)
                .padding(top = 22.dp, bottom = 16.dp),
        ) {
            HeadTile(head)
            Text(
                head.title,
                style = MaterialTheme.typography.headlineMedium,
                modifier = Modifier.padding(top = 16.dp, bottom = 6.dp).semantics { heading() },
            )
            Body(state, update.version.name, waiting)
        }
        Column(
            verticalArrangement = Arrangement.spacedBy(10.dp),
            modifier = Modifier.formWidth(PageWidth).padding(horizontal = 20.dp).padding(top = 12.dp, bottom = 16.dp),
        ) { Buttons(state, update) }
    }
}

/** Each state once, and a download at each quarter. */
@Composable
private fun SpokenState(state: UpdateState, title: String) {
    val quarter = (state as? UpdateState.Downloading)?.run { bytes * 4 / ready.offer.size } ?: 0
    val progress = stringResource(R.string.update_percent, (quarter * 25).toInt())
    val words = remember(title, quarter) { if (quarter == 0L) title else progress }
    Box(
        Modifier.size(1.dp).semantics {
            liveRegion = LiveRegionMode.Polite
            contentDescription = words
        },
    )
}

@Composable
private fun ColumnScope.Body(state: UpdateState, version: String, waiting: Int) = when (state) {
    UpdateState.Idle, UpdateState.Checking, is UpdateState.Downloaded, is UpdateState.Handed, is UpdateState.NotUpdated -> Unit
    is UpdateState.Checked -> Found(state.verdict, state.atMs, version, waiting)
    is UpdateState.SaleOpen -> Quiet(stringResource(R.string.update_sale_open_message))
    is UpdateState.AllowInstalls -> Quiet(stringResource(R.string.update_allow_message))
    is UpdateState.Downloading -> {
        Quiet(stringResource(R.string.update_go_on_selling))
        DownloadBar(state.bytes, state.ready.offer.size)
    }
    is UpdateState.Failed -> Quiet(state.fault.words())
}

@Composable
private fun ColumnScope.Found(verdict: Verdict, atMs: Long, version: String, waiting: Int) = when (verdict) {
    Verdict.UpToDate -> Quiet(checkedText(version, atMs))
    is Verdict.Ready -> WhatInstallBrings(verdict, version, waiting)
    is Verdict.ServerFirst -> {
        Quiet(stringResource(R.string.update_server_first_message, verdict.newest.name))
        VersionTable(verdict.newest.name, verdict.server.name, version)
        Quiet(stringResource(R.string.update_tell_the_owner))
    }
    is Verdict.ServerIsOlder -> Quiet(stringResource(R.string.update_server_older_message, version, verdict.server.name))
    is Verdict.CannotCheck -> Quiet(verdict.why.words())
    Verdict.NeedsHelp -> Quiet(stringResource(R.string.update_needs_help_message))
}

@Composable
private fun WhatInstallBrings(ready: Verdict.Ready, version: String, waiting: Int) {
    val offer = ready.offer
    Quiet(stringResource(R.string.update_you_have, version, offer.size.megabytes()))
    if (offer.whatsNew.isNotEmpty()) {
        Part(R.string.update_whats_new)
        offer.whatsNew.forEach { Point(it) }
    }
    Part(R.string.update_before)
    Quiet(if (waiting > 0) pluralStringResource(R.plurals.update_takes_waiting, waiting, waiting) else stringResource(R.string.update_takes))
    ready.newer?.let { Quiet(stringResource(R.string.update_newer, it.name), Modifier.padding(top = 12.dp)) }
}

@Composable
private fun Buttons(state: UpdateState, update: AppUpdate) {
    val wide = Modifier.fillMaxWidth()
    when (state) {
        UpdateState.Idle, UpdateState.Checking, is UpdateState.Handed -> Unit
        is UpdateState.Checked -> when (state.verdict) {
            is Verdict.Ready -> WideButton(stringResource(R.string.update_install), update::install)
            Verdict.UpToDate -> OutlinedPill(stringResource(R.string.update_check), update::check, wide)
            Verdict.NeedsHelp -> Unit
            is Verdict.ServerFirst, is Verdict.ServerIsOlder, is Verdict.CannotCheck ->
                OutlinedPill(stringResource(R.string.update_check_again), update::check, wide)
        }
        is UpdateState.SaleOpen -> WideButton(stringResource(R.string.update_to_the_sale), update::close)
        is UpdateState.AllowInstalls -> {
            WideButton(stringResource(R.string.update_open_setting), update::openSetting)
            OutlinedPill(stringResource(R.string.update_not_now), update::notNow, wide)
        }
        is UpdateState.Downloading -> OutlinedPill(stringResource(R.string.update_cancel), update::cancel, wide)
        is UpdateState.Downloaded, is UpdateState.NotUpdated -> WideButton(stringResource(R.string.update_install), update::install)
        is UpdateState.Failed -> WideButton(stringResource(R.string.try_again), update::install)
    }
}

@Composable
internal fun Quiet(text: String, modifier: Modifier = Modifier) =
    Text(text, style = MaterialTheme.typography.bodyLarge, color = AppColors.SecondaryText, modifier = modifier)
