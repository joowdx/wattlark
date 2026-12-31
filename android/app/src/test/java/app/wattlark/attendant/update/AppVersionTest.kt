package app.wattlark.attendant.update

import app.wattlark.attendant.BuildConfig
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** The same examples as the server and Gradle (tests/fixtures/app_versions.json). */
class AppVersionTest {
    private val examples = Json.decodeFromString<Examples>(
        checkNotNull(javaClass.getResource("/app_versions.json")).readText(),
    )

    @Test
    fun f031_a_version_and_its_code_are_the_same_both_ways() = examples.versions.forEach { (name, code) ->
        assertEquals(AppVersion(name, code), AppVersion.named(name))
        assertEquals(AppVersion(name, code), AppVersion.of(code))
    }

    @Test
    fun f031_an_app_from_before_shows_its_number() = examples.fromBefore.forEach { (name, code) ->
        assertEquals(name, AppVersion.of(code).name)
    }

    @Test
    fun f031_nothing_else_is_a_version() = examples.noVersion.forEach { assertNull(it, AppVersion.named(it)) }

    @Test
    fun f031_the_installed_app_has_a_version() =
        assertEquals(BuildConfig.VERSION_CODE, AppVersion.named(BuildConfig.VERSION_NAME)?.code)

    @Serializable
    private data class Examples(
        val versions: List<Example>,
        @SerialName("from_before") val fromBefore: List<Example>,
        @SerialName("no_version") val noVersion: List<String>,
    )

    @Serializable
    private data class Example(val name: String, val code: Int)
}
