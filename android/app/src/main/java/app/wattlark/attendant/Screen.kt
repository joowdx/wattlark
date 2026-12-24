package app.wattlark.attendant

import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.session.Gate
import app.wattlark.attendant.session.SessionState

/** Where the app stands; the root navigation follows it. */
sealed interface Screen {
    data object Loading : Screen

    /** [reason] says why an enrolled phone was sent back here (revoked, not enrolled). */
    data class Enrol(val reason: ErrorCode?) : Screen

    /** [reason] says why the last session ended. */
    data class SignIn(val reason: ErrorCode?) : Screen

    data class Home(val user: Ref) : Screen

    /** Home waits behind these for the same [user] (013 US7). */
    data class Locked(val user: Ref) : Screen

    data class ChoosePin(val user: Ref) : Screen
}

/** The 401 codes that mean the phone itself is no longer enrolled. */
val DEVICE_ENDED = setOf(ErrorCode.Revoked, ErrorCode.NotEnrolled)

fun screenOf(server: ServerAddress?, session: SessionState): Screen {
    val reason = (session as? SessionState.Ended)?.reason
    return when {
        session is SessionState.Unread -> Screen.Loading
        server == null -> Screen.Enrol(reason?.takeIf { it in DEVICE_ENDED })
        session is SessionState.Active -> screenOf(session)
        else -> Screen.SignIn(reason?.takeUnless { it in DEVICE_ENDED })
    }
}

private fun screenOf(session: SessionState.Active): Screen = when (session.gate) {
    Gate.Open -> Screen.Home(session.user)
    Gate.Locked -> Screen.Locked(session.user)
    Gate.ChoosingPin, Gate.ChangingPin -> Screen.ChoosePin(session.user)
}
