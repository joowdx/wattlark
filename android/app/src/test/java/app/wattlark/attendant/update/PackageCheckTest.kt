package app.wattlark.attendant.update

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** What a downloaded file must be before Android is asked (031 R7). */
class PackageCheckTest {
    private val installed = ReadPackage("app.wattlark.attendant", 400, setOf(KEY))
    private val offer = offerOf(ByteArray(1))
    private val newer = installed.copy(code = 401)

    @Test
    fun f031_a_newer_wattlark_with_the_same_key_is_good() = assertNull(faultIn(newer, offer, installed))

    @Test
    fun f031_everything_else_is_refused_with_its_reason() {
        val faults = mapOf(
            null to Fault.Damaged,
            newer.copy(name = "app.wattlark.other") to Fault.NotWattlark,
            newer.copy(certificates = setOf("b".repeat(64))) to Fault.OtherKey,
            newer.copy(certificates = setOf(KEY, "b".repeat(64))) to Fault.OtherKey,
            newer.copy(certificates = emptySet()) to Fault.OtherKey,
            installed to Fault.NotNewer,
            installed.copy(code = 399) to Fault.NotNewer,
            // The server said yes to 0.4.1, not to this one.
            newer.copy(code = 402) to Fault.Damaged,
        )

        faults.forEach { (read, fault) -> assertEquals("$read", fault, faultIn(read, offer, installed)) }
    }

    @Test
    fun f031_two_unknown_keys_are_not_the_same_key() =
        assertEquals(Fault.OtherKey, faultIn(newer.copy(certificates = emptySet()), offer, installed.copy(certificates = emptySet())))
}
