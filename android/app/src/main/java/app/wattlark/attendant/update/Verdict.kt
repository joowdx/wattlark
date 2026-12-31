package app.wattlark.attendant.update

import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.AppAnswer
import app.wattlark.attendant.api.AppOffer
import app.wattlark.attendant.api.NamedVersion
import kotlinx.serialization.Serializable

/** The app that is running, with the SHA-256 of each certificate it is signed with. */
data class Installed(val version: AppVersion, val certificates: Set<String>)

/** An app that the server hands out. */
@Serializable
data class Offer(val version: AppVersion, val size: Long, val sha256: String, val certificate: String, val whatsNew: List<String>)

/** Why the app cannot say whether there is an update. */
enum class Why { NoConnection, NotTheShop, ServerTooOld, NotUnderstood }

/** What a check came to (031 data-model "Verdict"). Only [Ready] has Install. */
sealed interface Verdict {
    data class CannotCheck(val why: Why) : Verdict

    data class ServerIsOlder(val server: AppVersion) : Verdict

    /** [newer] is a release that needs a newer server. */
    data class Ready(val offer: Offer, val newer: AppVersion?) : Verdict

    /** The app on offer is signed with another key, so Android would refuse it. */
    data object NeedsHelp : Verdict

    data class ServerFirst(val newest: AppVersion, val server: AppVersion) : Verdict

    data object UpToDate : Verdict
}

/** The only place that decides whether an app is installed; what the server supports only the server says. */
fun verdict(installed: Installed, result: ApiResult<AppAnswer>): Verdict {
    val answer = when (result) {
        is ApiResult.Ok -> result.value
        is ApiResult.Unreachable -> return Verdict.CannotCheck(Why.NoConnection)
        is ApiResult.Untrusted -> return Verdict.CannotCheck(Why.NotTheShop)
        is ApiResult.Refused -> return Verdict.CannotCheck(if (result.status == 404) Why.ServerTooOld else Why.NotUnderstood)
        is ApiResult.UnsupportedApi, ApiResult.AppOutdated -> return Verdict.CannotCheck(Why.NotUnderstood)
    }
    val notUnderstood = Verdict.CannotCheck(Why.NotUnderstood)
    val server = answer.server.read() ?: return notUnderstood
    val offer = answer.offer?.let { it.read() ?: return notUnderstood }
    val release = answer.newestRelease?.let { it.read() ?: return notUnderstood }?.takeIf { it > server }
    val app = offer?.takeIf { it.version > installed.version }
    val supported = app != null && answer.offer.supported
    return when {
        installed.version > server -> Verdict.ServerIsOlder(server)
        app != null && supported && app.certificate in installed.certificates -> Verdict.Ready(app, release)
        supported -> Verdict.NeedsHelp
        app != null || release != null -> Verdict.ServerFirst(listOfNotNull(app?.version, release).max(), server)
        else -> Verdict.UpToDate
    }
}

private const val LARGEST = 200_000_000L
private val SHA_256 = Regex("[0-9a-f]{64}")

private fun NamedVersion.read() = AppVersion.named(version)?.takeIf { it.code == code }

private fun AppOffer.read(): Offer? {
    val version = NamedVersion(version, code).read() ?: return null
    val isWhole = size in 1..LARGEST && SHA_256.matches(sha256) && SHA_256.matches(certificate)
    return if (isWhole) Offer(version, size, sha256, certificate, whatsNew) else null
}
