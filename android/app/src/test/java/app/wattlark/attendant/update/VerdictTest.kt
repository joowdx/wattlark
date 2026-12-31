package app.wattlark.attendant.update

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.AppAnswer
import app.wattlark.attendant.api.refusalOf
import java.io.IOException
import kotlinx.serialization.SerializationException
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The one decision whether an app may be installed (031 data-model "Verdict"). */
class VerdictTest {
    private val installed = Installed(version("0.4.0"), setOf(KEY))

    @Test
    fun f031_as1_1_a_newer_app_that_the_server_supports_can_be_installed() {
        val verdict = verdict(installed, answer(server = "0.4.1", app = "0.4.1"))

        assertEquals(Verdict.Ready(offered("0.4.1"), newer = null), verdict)
    }

    @Test
    fun f031_as1_3_the_newest_app_of_the_server_is_up_to_date() {
        assertEquals(Verdict.UpToDate, verdict(installed, answer(server = "0.4.0", app = "0.4.0")))
        assertEquals("no app on offer", Verdict.UpToDate, verdict(installed, answer(server = "0.4.1", app = null)))
    }

    @Test
    fun f031_as2_1_a_newer_release_needs_the_server_first() = assertEquals(
        Verdict.ServerFirst(version("0.5.0"), server = version("0.4.0")),
        verdict(installed, answer(server = "0.4.0", app = "0.4.0", release = "0.5.0")),
    )

    @Test
    fun f031_as2_1_an_app_that_the_server_does_not_support_needs_the_server_first() = assertEquals(
        Verdict.ServerFirst(version("0.4.1"), server = version("0.4.1")),
        verdict(installed, answer(server = "0.4.1", app = "0.4.1", supported = "false")),
    )

    @Test
    fun f031_as2_2_the_servers_own_app_is_offered_and_the_newer_release_named() = assertEquals(
        Verdict.Ready(offered("0.4.1"), newer = version("0.5.0")),
        verdict(installed, answer(server = "0.4.1", app = "0.4.1", release = "0.5.0")),
    )

    @Test
    fun f031_as2_4_without_an_answer_nothing_is_offered() {
        val none = IOException("no answer")
        val whys = mapOf(
            ApiResult.Unreachable(none) to Why.NoConnection,
            ApiResult.Untrusted(none) to Why.NotTheShop,
            ApiResult.UnsupportedApi("another shape") to Why.NotUnderstood,
            refusalOf(404, body = null) to Why.ServerTooOld,
            refusalOf(500, body = null) to Why.NotUnderstood,
            ApiResult.AppOutdated to Why.NotUnderstood,
        )

        whys.forEach { (answer, why) -> assertEquals(Verdict.CannotCheck(why), verdict(installed, answer)) }
    }

    @Test
    fun f031_as2_5_a_server_that_was_put_back_is_older() = assertEquals(
        Verdict.ServerIsOlder(version("0.3.0")),
        verdict(installed, answer(server = "0.3.0", app = "0.3.0", release = "0.5.0")),
    )

    @Test
    fun f031_an_app_signed_by_someone_else_needs_help() {
        val answer = answer(server = "0.4.1", app = "0.4.1", certificate = "b".repeat(64))

        assertEquals(Verdict.NeedsHelp, verdict(installed, answer))
        assertEquals("nothing is known of the installed app", Verdict.NeedsHelp, verdict(installed.copy(certificates = emptySet()), answer))
    }

    @Test
    fun f031_an_app_from_before_the_shared_number_is_older_than_every_version() = assertEquals(
        Verdict.Ready(offered("0.4.0"), newer = null),
        verdict(installed.copy(version = AppVersion.of(14)), answer(server = "0.4.0", app = "0.4.0")),
    )

    /** Every combination of older, equal and newer app, server and release, with each answer to "supported". */
    @Test
    fun f031_sc002_install_shows_only_with_a_clear_yes_for_a_newer_app() {
        val versions = listOf(null, "0.3.9", "0.4.0", "0.4.1", "nonsense")
        var ready = 0
        for (server in versions) for (app in versions) for (release in versions) for (supported in listOf("true", "false", "null", "\"yes\"", "1", null)) {
            val verdict = verdict(installed, answer(server, app, release, supported))
            val clear = supported == "true" && app == "0.4.1" && server in listOf("0.4.0", "0.4.1") && release != "nonsense"
            assertEquals("server $server, app $app, release $release, supported $supported gave $verdict", clear, verdict is Verdict.Ready)
            if (clear) ready++
        }
        assertEquals("with no, an older, an equal and a newer release", 8, ready)
    }

    @Test
    fun f031_sc002_an_offer_that_is_not_whole_is_not_understood() {
        val whole = body("0.4.1", "0.4.1", null, "true", KEY)
        assertTrue(verdict(installed, read(whole)) is Verdict.Ready)
        val broken = listOf(
            whole.replace(""","sha256":"$SHA"""", ""),
            whole.replace(SHA, "ab"),
            whole.replace(KEY, "z".repeat(64)),
            whole.replace(""""size":1000""", """"size":0"""),
            whole.replace(""""size":1000""", """"size":200000001"""),
            whole.replace(""""code":401""", """"code":402"""),
            whole.replace(""","whats_new":["Faster."]""", ""),
        )

        broken.forEach {
            assertFalse("nothing was replaced", it == whole)
            assertEquals(it, Verdict.CannotCheck(Why.NotUnderstood), verdict(installed, read(it)))
        }
    }

    @Test
    fun f031_a_new_field_is_passed_over() {
        val more = body("0.4.1", "0.4.1", null, "true", KEY).replace(""""size":1000""", """"size":1000,"colour":"green"""")

        assertTrue(verdict(installed, read(more)) is Verdict.Ready)
    }

    private fun offered(name: String) = Offer(version(name), 1_000, SHA, KEY, listOf("Faster."))

    private fun answer(server: String?, app: String?, release: String? = null, supported: String? = "true", certificate: String = KEY) =
        read(body(server, app, release, supported, certificate))

    private fun read(body: String): ApiResult<AppAnswer> = try {
        ApiResult.Ok(ApiJson.decodeFromString(body))
    } catch (e: SerializationException) {
        ApiResult.UnsupportedApi(e.message.orEmpty())
    }

    private fun body(server: String?, app: String?, release: String?, supported: String?, certificate: String): String {
        val says = supported?.let { ""","supported":$it""" }.orEmpty()
        val offer = app?.let { """{${numbers(it)}$says,"size":1000,"sha256":"$SHA","certificate":"$certificate","whats_new":["Faster."]}""" }
        return """{"server":${server?.let { "{${numbers(it)}}" }},"offer":$offer,"newest_release":${release?.let { "{${numbers(it)}}" }}}"""
    }

    private fun numbers(name: String) = """"version":"$name","code":${AppVersion.named(name)?.code ?: 999}"""

    private companion object {
        val KEY = "a".repeat(64)
        val SHA = "c".repeat(64)
    }
}

internal fun version(name: String) = checkNotNull(AppVersion.named(name))
