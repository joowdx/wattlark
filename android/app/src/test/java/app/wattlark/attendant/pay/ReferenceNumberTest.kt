package app.wattlark.attendant.pay

import java.io.File
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** By the examples that the server's tests use too (026 research R5). */
class ReferenceNumberTest {
    @Serializable
    private data class Valid(val text: String, val key: String)

    @Serializable
    private data class Examples(val valid: List<Valid>, val invalid: List<String>, val same: List<List<String>>, val different: List<List<String>>)

    private val examples = Json { ignoreUnknownKeys = true }
        .decodeFromString(Examples.serializer(), File("../../tests/fixtures/references.json").readText())

    @Test
    fun f026_as6_7_a_reference_is_kept_as_typed_and_compared_by_its_key() = examples.valid.forEach { (text, key) ->
        assertEquals(text, key, ReferenceNumber.key(text))
        assertEquals(text.trim(' '), ReferenceNumber.of(text))
    }

    @Test
    fun f026_as6_7_other_text_is_no_reference() = examples.invalid.forEach {
        assertNull(it, ReferenceNumber.key(it))
        assertNull(it, ReferenceNumber.of(it))
    }

    @Test
    fun f026_as6_7_only_spaces_hyphens_and_capitals_do_not_count() {
        examples.same.forEach { (one, other) -> assertEquals(ReferenceNumber.key(one), ReferenceNumber.key(other)) }
        examples.different.forEach { (one, other) -> assertNotEquals(ReferenceNumber.key(one), ReferenceNumber.key(other)) }
    }
}
