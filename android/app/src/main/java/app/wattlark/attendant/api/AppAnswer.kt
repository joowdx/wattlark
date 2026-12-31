package app.wattlark.attendant.api

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

/** What this server says an app may become (031 contracts/attendant-api.md). No field of [server] or [offer] has a default: without it the answer is not understood. */
@Serializable
data class AppAnswer(
    val server: NamedVersion,
    val offer: AppOffer? = null,
    /** Only one that is newer than the server. */
    @SerialName("newest_release") val newestRelease: NamedVersion? = null,
)

@Serializable
data class NamedVersion(val version: String, val code: Int)

@Serializable
data class AppOffer(
    val version: String,
    val code: Int,
    val supported: Boolean,
    val size: Long,
    val sha256: String,
    val certificate: String,
    @SerialName("whats_new") val whatsNew: List<String>,
)
