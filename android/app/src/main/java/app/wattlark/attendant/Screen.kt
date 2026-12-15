package app.wattlark.attendant

import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.session.SessionState

/** States that stop the app until they are dealt with (contracts/app-ui.md "Navigation"). */
enum class Block {
    /** 426: the server needs a newer app. */
    UpdateNeeded,

    /** 503 `audit_broken`: the server refuses every write. */
    RecordingStopped,
}

/** Where the app stands; the root navigation follows it. */
sealed interface Screen {
    data object Loading : Screen

    /** [reason] says why an enrolled phone was sent back here (revoked, not enrolled). */
    data class Enrol(val reason: ErrorCode?) : Screen

    /** [reason] says why the last session ended. */
    data class SignIn(val reason: ErrorCode?) : Screen

    data class Home(val user: Ref) : Screen

    data class Blocked(val block: Block) : Screen
}

/** The 401 codes that mean the phone itself is no longer enrolled. */
val DEVICE_ENDED = setOf(ErrorCode.Revoked, ErrorCode.NotEnrolled)

fun screenOf(server: ServerAddress?, session: SessionState, block: Block? = null): Screen {
    val reason = (session as? SessionState.Ended)?.reason
    return when {
        block != null && server != null -> Screen.Blocked(block)
        server == null -> Screen.Enrol(reason?.takeIf { it in DEVICE_ENDED })
        session is SessionState.Active -> Screen.Home(session.user)
        else -> Screen.SignIn(reason?.takeUnless { it in DEVICE_ENDED })
    }
}
