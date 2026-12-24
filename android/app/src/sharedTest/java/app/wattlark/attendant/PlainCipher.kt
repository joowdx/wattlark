package app.wattlark.attendant

import app.wattlark.attendant.device.TokenCipher

/** Seals nothing, so that a test sees what is stored. The Keystore is not on the JVM. */
object PlainCipher : TokenCipher {
    override fun seal(plain: ByteArray) = plain

    override fun open(sealed: ByteArray) = sealed
}
