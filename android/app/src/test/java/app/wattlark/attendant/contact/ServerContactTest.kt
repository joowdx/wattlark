package app.wattlark.attendant.contact

import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.Standing
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.session.SessionState
import app.wattlark.attendant.wait
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.toList
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.currentTime
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.IOException
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds

/** Research R15: asked every 3 seconds, given up after 2, shown as offline after 5. */
@OptIn(ExperimentalCoroutinesApi::class)
class ServerContactTest {
    @get:Rule
    val folder = TemporaryFolder()

    private val waiting = MutableStateFlow(0)
    private val asked = mutableListOf<Long>()
    private var answer: suspend () -> ApiResult<Standing> = HERE

    @Test
    fun f013_contact_is_made_every_3_seconds_while_on_screen() = runTest {
        val contact = contact()
        advanceTimeBy(9.seconds + 1.milliseconds)
        assertEquals(listOf(0L, 3_000, 6_000, 9_000), asked)
        assertEquals(ServerState.Here, contact.state.value)

        contact.stop()
        advanceTimeBy(60.seconds)
        assertEquals(4, asked.size)
    }

    @Test
    fun f013_contact_is_tried_each_second_after_a_failure() = runTest {
        contact()
        advanceTimeBy(1.seconds)
        answer = GONE
        advanceTimeBy(5.seconds + 1.milliseconds)

        assertEquals(listOf(0L, 3_000, 4_000, 5_000, 6_000), asked)
    }

    @Test
    fun f013_as2_5_a_connection_that_comes_and_goes_shows_nothing() = runTest {
        val contact = contact()
        val seen = seen(contact)
        repeat(10) {
            answer = GONE
            advanceTimeBy(4.seconds)
            answer = HERE
            advanceTimeBy(3.seconds)
        }

        assertEquals(listOf<ServerState>(ServerState.Here), seen)
    }

    @Test
    fun f013_sc003_offline_shows_within_10_seconds() = runTest {
        for (lost in listOf(GONE, SILENT)) {
            answer = HERE
            val contact = contact()
            advanceTimeBy(1.milliseconds)
            answer = lost
            val from = currentTime

            while (contact.state.value !is ServerState.Away) advanceTimeBy(100.milliseconds)

            assertTrue("shown after ${currentTime - from} ms", currentTime - from in 5_000..8_200)
            contact.stop()
        }
    }

    @Test
    fun f013_sc003_the_bar_starts_to_clear_within_10_seconds() = runTest {
        answer = SILENT
        val contact = contact()
        advanceTimeBy(60.seconds)
        assertEquals("since the first try that failed", ServerState.Away(sinceMs = 0), contact.state.value)
        answer = HERE
        val from = currentTime

        while (contact.state.value is ServerState.Away) advanceTimeBy(100.milliseconds)

        assertTrue(currentTime - from <= 3_100)
        assertEquals(ServerState.Done, contact.state.value)
        advanceTimeBy(1_900.milliseconds)
        assertEquals(ServerState.Done, contact.state.value)
        advanceTimeBy(200.milliseconds)
        assertEquals(ServerState.Here, contact.state.value)
    }

    @Test
    fun f013_contact_says_that_it_sends_until_nothing_waits() = runTest {
        waiting.value = 3
        answer = GONE
        val contact = contact()
        advanceTimeBy(10.seconds)
        answer = HERE
        advanceTimeBy(1.seconds + 1.milliseconds)
        assertEquals(ServerState.Sending, contact.state.value)

        waiting.value = 1
        advanceTimeBy(30.seconds)
        assertEquals(ServerState.Sending, contact.state.value)

        waiting.value = 0
        runCurrent()
        assertEquals(ServerState.Done, contact.state.value)
    }

    @Test
    fun f013_contact_says_that_it_sends_what_waited_since_the_app_was_closed() = runTest {
        waiting.value = 2
        val contact = contact()
        runCurrent()

        assertEquals(ServerState.Sending, contact.state.value)
    }

    @Test
    fun f013_contact_says_nothing_of_a_record_that_waits_while_the_server_is_here() = runTest {
        val contact = contact()
        val seen = seen(contact)
        advanceTimeBy(1.seconds)
        waiting.value = 1
        advanceTimeBy(20.seconds)

        assertEquals(listOf<ServerState>(ServerState.Here), seen)
    }

    @Test
    fun f013_contact_says_that_the_server_does_not_record() = runTest {
        answer = { ApiResult.Ok(STANDING.copy(recording = false)) }
        val contact = contact()
        runCurrent()
        assertEquals(ServerState.NotRecording, contact.state.value)

        answer = HERE
        advanceTimeBy(3.seconds + 1.milliseconds)
        assertEquals(ServerState.Here, contact.state.value)
    }

    @Test
    fun f013_contact_says_that_the_app_is_too_old() = runTest {
        answer = { ApiResult.AppOutdated }
        val contact = contact()
        runCurrent()
        assertEquals(ServerState.TooOld, contact.state.value)
    }

    @Test
    fun f017_as2_5_the_request_for_an_update_leaves_the_enrolment_and_what_waits() = runBlocking {
        TestShop(folder.root).use { shop ->
            val before = shop.container
            before.records.wait(before.records.enrolments().single(), "a1")
            repeat(5) { shop.server.enqueue(apiResponse(426, """{"message":"Update the app","code":"app_outdated"}""")) }

            val onScreen = launch { before.keepContact() }
            before.contact.state.first { it == ServerState.TooOld }
            assertEquals(ApiResult.AppOutdated, before.call { me() })
            onScreen.cancelAndJoin()

            val updated = shop.started()
            assertEquals("phone-token", updated.deviceStore.deviceToken())
            assertEquals(before.deviceStore.server.first(), updated.deviceStore.server.first())
            updated.session.state.first { it != SessionState.Unread }
            assertEquals("session-token", updated.session.token)
            assertEquals(listOf("a1"), updated.records.records.first().map { it.made.key })
        }
    }

    @Test
    fun f013_contact_takes_a_failing_server_as_away_and_a_refusal_as_here() = runTest {
        answer = { ApiResult.Refused(500, ErrorCode.Unknown, null) }
        val contact = contact()
        advanceTimeBy(6.seconds)
        assertTrue(contact.state.value is ServerState.Away)

        answer = { ApiResult.Refused(401, ErrorCode.NotEnrolled, null) }
        advanceTimeBy(1.seconds)
        assertEquals(ServerState.Done, contact.state.value)
    }

    @Test
    fun f013_contact_is_tried_at_once_when_the_network_changes() = runTest {
        val contact = contact()
        advanceTimeBy(1.seconds)

        contact.tryNow()
        runCurrent()

        assertEquals(listOf(0L, 1_000), asked)
    }

    private fun TestScope.contact() = ServerContact(
        scope = backgroundScope,
        waiting = waiting,
        now = { currentTime },
        ask = {
            asked += currentTime
            answer()
        },
    ).also { it.start() }

    private fun TestScope.seen(contact: ServerContact) = mutableListOf<ServerState>().also {
        backgroundScope.launch { contact.state.toList(it) }
        runCurrent()
    }

    private companion object {
        val STANDING = Standing(through = 0, revoked = false, signIn = "live", session = "live", recording = true, methodsRevision = 0)
        val HERE: suspend () -> ApiResult<Standing> = { ApiResult.Ok(STANDING) }
        val GONE: suspend () -> ApiResult<Standing> = { ApiResult.Unreachable(IOException("refused")) }
        val SILENT: suspend () -> ApiResult<Standing> = { awaitCancellation() }
    }
}
