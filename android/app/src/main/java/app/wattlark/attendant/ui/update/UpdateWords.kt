package app.wattlark.attendant.ui.update

import androidx.annotation.DrawableRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.wattlark.attendant.R
import app.wattlark.attendant.update.Fault
import app.wattlark.attendant.update.UpdateState
import app.wattlark.attendant.update.Verdict
import app.wattlark.attendant.update.Why

internal enum class Tone { Highlight, Quiet, Warning }

/** What stands on top of the page in each state. The [title] is also what a screen reader says of it. */
internal class UpdateHead(@DrawableRes val icon: Int, val tone: Tone, val title: String)

@Composable
internal fun UpdateState.head(): UpdateHead = when (this) {
    UpdateState.Idle, UpdateState.Checking -> UpdateHead(R.drawable.ic_download, Tone.Quiet, stringResource(R.string.update_checking))
    is UpdateState.Checked -> verdict.head()
    is UpdateState.SaleOpen -> warning(R.string.update_sale_open)
    is UpdateState.AllowInstalls -> download(stringResource(R.string.update_allow))
    is UpdateState.Downloading -> download(stringResource(R.string.update_downloading, ready.offer.version.name))
    is UpdateState.Downloaded, is UpdateState.Handed -> download(stringResource(R.string.update_downloaded))
    is UpdateState.NotUpdated -> warning(R.string.update_not_updated)
    is UpdateState.Failed -> warning(R.string.update_failed)
}

@Composable
private fun Verdict.head(): UpdateHead = when (this) {
    Verdict.UpToDate -> UpdateHead(R.drawable.ic_tick, Tone.Quiet, stringResource(R.string.update_none))
    is Verdict.Ready -> download(stringResource(R.string.update_available, offer.version.name))
    is Verdict.ServerFirst -> UpdateHead(R.drawable.ic_server, Tone.Warning, stringResource(R.string.update_server_first))
    is Verdict.ServerIsOlder -> UpdateHead(R.drawable.ic_server, Tone.Warning, stringResource(R.string.update_server_older))
    is Verdict.CannotCheck -> warning(R.string.update_cannot_check)
    Verdict.NeedsHelp -> warning(R.string.update_needs_help)
}

private fun download(title: String) = UpdateHead(R.drawable.ic_download, Tone.Highlight, title)

@Composable
private fun warning(title: Int) = UpdateHead(R.drawable.ic_warning, Tone.Warning, stringResource(title))

@Composable
internal fun Why.words() = stringResource(
    when (this) {
        Why.NoConnection -> R.string.update_no_connection
        Why.NotTheShop -> R.string.update_not_the_shop
        Why.ServerTooOld -> R.string.update_server_too_old
        Why.NotUnderstood -> R.string.update_not_understood
    },
)

@Composable
internal fun Fault.words() = when (this) {
    Fault.NoConnection -> stringResource(R.string.update_fault_connection)
    Fault.Damaged -> stringResource(R.string.update_fault_damaged)
    Fault.NotWattlark -> stringResource(R.string.update_fault_not_wattlark)
    Fault.OtherKey -> stringResource(R.string.update_fault_other_key)
    Fault.NotNewer -> stringResource(R.string.update_fault_not_newer)
    is Fault.TooLittleRoom -> stringResource(R.string.update_fault_room, needed.megabytes())
}

private const val MB = 1_000_000L

/** Of something that is there, never none. */
internal fun Long.megabytes(): Long = ((this + MB - 1) / MB)

internal fun Long.wholeMegabytes(): Long = this / MB
