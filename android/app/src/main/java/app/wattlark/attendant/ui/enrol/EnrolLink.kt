package app.wattlark.attendant.ui.enrol

import app.wattlark.attendant.api.PinnedTls
import app.wattlark.attendant.device.ServerAddress
import okhttp3.HttpUrl
import java.net.URI
import java.net.URLDecoder

/** The TLS port the shop server listens on unless the owner changed it (research R2). */
const val DEFAULT_TLS_PORT = 8721

/** What the owner's QR code carries: `wattlark://enrol?h=<host:port>&c=<code>&p=<spki-sha256-hex>`. */
data class EnrolLink(val server: ServerAddress, val code: String) {
    companion object {
        fun parse(text: String): EnrolLink? {
            val uri = runCatching { URI(text.trim()) }.getOrNull() ?: return null
            if (!uri.scheme.equals("wattlark", ignoreCase = true) || !uri.host.equals("enrol", ignoreCase = true)) {
                return null
            }
            val query = uri.rawQuery?.split('&').orEmpty().associate { pair ->
                val (key, value) = pair.split('=', limit = 2).let { it[0] to it.getOrElse(1) { "" } }
                key to URLDecoder.decode(value, Charsets.UTF_8.name())
            }
            val (host, port) = parseHostPort(query["h"] ?: return null) ?: return null
            val pin = query["p"]?.takeIf { runCatching { PinnedTls.parsePin(it) }.isSuccess } ?: return null
            val code = query["c"]?.takeIf { it.isNotBlank() } ?: return null
            return EnrolLink(ServerAddress(host, port, pin.lowercase()), formatCode(code))
        }
    }
}

/** `host`, `host:port` or `[v6]:port` as typed; the port defaults to [DEFAULT_TLS_PORT]. */
fun parseHostPort(text: String): Pair<String, Int>? {
    val trimmed = text.trim().removePrefix("https://").trimEnd('/')
    val bracketed = trimmed.startsWith("[")
    val portText = when {
        bracketed -> trimmed.substringAfter("]", "").removePrefix(":")
        trimmed.count { it == ':' } == 1 -> trimmed.substringAfter(':')
        else -> ""
    }
    val host = when {
        bracketed -> trimmed.substringAfter('[').substringBefore(']')
        trimmed.count { it == ':' } == 1 -> trimmed.substringBefore(':')
        else -> trimmed
    }
    val port = if (portText.isEmpty()) DEFAULT_TLS_PORT else portText.toIntOrNull() ?: return null
    if (host.isEmpty() || port !in 1..65535) return null
    val canonical = runCatching { HttpUrl.Builder().scheme("https").host(host).build().host }.getOrNull() ?: return null
    return canonical to port
}

/** Shows a typed code the way the owner's screen does (`ABCD-EFGH`); the server judges it. */
fun formatCode(text: String): String {
    val plain = text.filter { it.isLetterOrDigit() }.uppercase()
    return if (plain.length == 8) "${plain.take(4)}-${plain.drop(4)}" else text.trim().uppercase()
}
