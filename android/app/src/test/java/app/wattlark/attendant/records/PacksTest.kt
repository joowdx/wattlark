package app.wattlark.attendant.records

import app.wattlark.attendant.api.ApiJson
import java.io.File
import kotlinx.serialization.Serializable
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/**
 * Units as packs and back, over the examples that the web's tests read too (027 research R8).
 *
 * Not run yet: written before 024 and 025 were in this branch.
 */
class PacksTest {
    @Serializable
    private data class Examples(val typed: List<Typed>, val shown: List<Shown>)

    @Serializable
    private data class Typed(val what: String, val holds: Long, val packs: String, val units: String, val together: Long?)

    @Serializable
    private data class Shown(val what: String, val unit: String, val pack: Pack?, val units: Long, val amount: String, val packs: String?)

    private val examples = ApiJson.decodeFromString<Examples>(File("../../tests/fixtures/packs.json").readText())

    @Test
    fun f027_as6_2_packs_and_units_typed_make_units() = examples.typed.forEach {
        assertEquals(it.what, it.together, Pack("jug", it.holds).together(it.packs, it.units))
    }

    @Test
    fun f027_as6_2_more_than_can_be_counted_is_no_amount() = assertNull(Pack("jug", 100_000).together("9".repeat(18), ""))

    @Test
    fun f027_as6_3_units_are_shown_in_packs_too() = examples.shown.forEach {
        assertEquals(it.what, it.amount, amountText(it.units, it.unit))
        assertEquals(it.what, it.packs, packsText(it.units, it.unit, it.pack))
    }
}
