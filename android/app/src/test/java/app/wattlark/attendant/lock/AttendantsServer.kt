package app.wattlark.attendant.lock

import app.wattlark.attendant.api.apiResponse
import java.util.concurrent.CopyOnWriteArrayList
import mockwebserver3.Dispatcher
import mockwebserver3.MockResponse
import mockwebserver3.RecordedRequest
import mockwebserver3.SocketEffect

/** The shop's server as the lock meets it: it answers by path, and cuts every call off while [away]. */
class AttendantsServer : Dispatcher() {
    @Volatile var away = false

    /** The answer to `POST sessions`. */
    @Volatile var signIn: MockResponse = apiResponse(401, """{"message":"wrong username or password","code":"bad_credentials"}""")
    @Volatile var session = "live"
    @Volatile var signInStands = "live"
    @Volatile var revoked = false
    val asked = CopyOnWriteArrayList<RecordedRequest>()

    fun accepts(id: String, name: String, token: String = "$id-token") {
        signIn = apiResponse(201, signedIn(id, name, token))
    }

    fun count(call: String) = asked.count { "${it.method} ${it.url.encodedPath.substringAfter("/v1/")}" == call }

    override fun peek(): MockResponse = if (away) CUT_OFF else super.peek()

    override fun dispatch(request: RecordedRequest): MockResponse {
        asked += request
        return when (request.url.encodedPath.substringAfter("/v1/")) {
            "sessions" -> signIn
            "sessions/resumed" -> apiResponse(201, signedIn("u1", "Ana", "resumed-token"))
            "sessions/current" -> apiResponse(204)
            "contact" -> apiResponse(200, """{"through":0,"revoked":$revoked,"sign_in":"$signInStands","session":"$session","recording":true,"methods_revision":0}""")
            "records" -> apiResponse(200, """{"results":[{"seq":1,"key":"k1","result":"stored","body":{}}],"through":1}""")
            else -> apiResponse(200, "{}")
        }
    }

    private fun signedIn(id: String, name: String, token: String) =
        """{"session_token":"$token","user":{"id":"$id","name":"$name"},"idle_limit_ms":900000,"sign_in_id":"$id-sign-in","sign_in_key":"$id-key"}"""

    private companion object {
        val CUT_OFF = MockResponse.Builder().onRequestStart(SocketEffect.CloseStream()).build()
    }
}
