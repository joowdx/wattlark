package app.wattlark.attendant.ui.offline

import androidx.annotation.PluralsRes
import androidx.annotation.StringRes
import androidx.compose.material3.ColorScheme
import androidx.compose.ui.graphics.Color
import app.wattlark.attendant.R
import app.wattlark.attendant.contact.ServerState
import app.wattlark.attendant.ui.theme.AppColors

enum class BarTone {
    Plain,
    Highlight,
    Warning,
    ;

    /** The ground and the text on it. */
    fun colors(scheme: ColorScheme): Pair<Color, Color> = when (this) {
        Plain -> AppColors.Sheet to AppColors.Text
        Highlight -> scheme.primary to scheme.onPrimary
        Warning -> AppColors.Warning to AppColors.OnBanner
    }
}

/** What the bar can say; [counted] when records wait (contracts/app-ui.md "The bar"). */
enum class BarMessage(val tone: BarTone, @StringRes val alone: Int, @PluralsRes val counted: Int?) {
    Offline(BarTone.Plain, R.string.bar_offline, R.plurals.bar_offline_waiting),
    Sending(BarTone.Highlight, R.string.bar_back, R.plurals.bar_sending),
    Back(BarTone.Highlight, R.string.bar_back, null),
    NotRecording(BarTone.Warning, R.string.bar_not_recording, R.plurals.bar_not_recording_waiting),
    TooOld(BarTone.Warning, R.string.bar_too_old, R.plurals.bar_too_old_waiting),
}

data class OfflineBarState(val message: BarMessage, val waiting: Int)

/** Null while there is nothing to say. */
fun offlineBar(server: ServerState, waiting: Int): OfflineBarState? = when (server) {
    ServerState.Here -> null
    is ServerState.Away -> OfflineBarState(BarMessage.Offline, waiting)
    ServerState.Sending -> OfflineBarState(BarMessage.Sending, waiting)
    ServerState.Done -> OfflineBarState(BarMessage.Back, waiting = 0)
    ServerState.NotRecording -> OfflineBarState(BarMessage.NotRecording, waiting)
    ServerState.TooOld -> OfflineBarState(BarMessage.TooOld, waiting)
}
