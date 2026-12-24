package app.wattlark.attendant

import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.session.SessionState

/** The session of a signed-in [user], whose username is their name. */
fun sessionOf(user: Ref, token: String? = "session-token", signInId: String = "sign-in-1", signInKey: String = "key-${user.id}") =
    SessionState.Active(token, user, signInId, signInKey, username = user.name.lowercase())
