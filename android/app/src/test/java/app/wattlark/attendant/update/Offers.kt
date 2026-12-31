package app.wattlark.attendant.update

import java.security.MessageDigest

internal val KEY = "a".repeat(64)

/** The server's offer of [file] as version [name]. */
internal fun offerOf(file: ByteArray, name: String = "0.4.1") =
    Offer(version(name), file.size.toLong(), MessageDigest.getInstance("SHA-256").digest(file).joinToString("") { "%02x".format(it) }, KEY, listOf("Faster."))
