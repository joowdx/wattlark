package app.wattlark.attendant.api

import kotlinx.coroutines.CancellationException
import kotlinx.serialization.SerializationException
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.decodeFromJsonElement
import kotlinx.serialization.json.jsonObject
import okhttp3.Interceptor
import okhttp3.Response as HttpResponse
import retrofit2.Response
import java.io.IOException
import java.security.cert.CertificateException
import javax.net.ssl.SSLHandshakeException
import javax.net.ssl.SSLPeerUnverifiedException

/** What one call to the shop server came to. The app shows it; the server decided it. */
sealed interface ApiResult<out T> {
    /** [through] is the last record of this tablet that a read answer includes. */
    data class Ok<T>(val value: T, val through: Long? = null) : ApiResult<T>

    /** The server refused with a contract error [code]; [body] keeps extras such as current prices. */
    data class Refused(
        val status: Int,
        val code: ErrorCode,
        val message: String?,
        val errors: Map<String, List<String>> = emptyMap(),
        val retryAfterSeconds: Long? = null,
        val body: JsonObject? = null,
    ) : ApiResult<Nothing>

    /** 426: this app is older than the server accepts. */
    data object AppOutdated : ApiResult<Nothing>

    /** No answer from the shop server: nothing was recorded. */
    data class Unreachable(val cause: IOException) : ApiResult<Nothing>

    /** The server's key or host is not the enrolled one. */
    data class Untrusted(val cause: IOException) : ApiResult<Nothing>

    /** The server speaks an API version this app does not (FR-020), or broke the v1 shapes. */
    data class UnsupportedApi(val detail: String) : ApiResult<Nothing>
}

/** The contract's error `code`s; [Unknown] for any code this app version does not know. */
enum class ErrorCode(val wire: String) {
    NoSession("no_session"),
    Idle("idle"),
    SignedOut("signed_out"),
    Replaced("replaced"),
    ShiftClosed("shift_closed"),
    Disabled("disabled"),
    PasswordReset("password_reset"),
    Revoked("revoked"),
    NotEnrolled("not_enrolled"),
    OwnerAccount("owner_account"),
    WrongShop("wrong_shop"),
    NotFound("not_found"),
    ShiftOpen("shift_open"),
    NoOpenShift("no_open_shift"),
    PriceChanged("price_changed"),

    /** Nothing is added to an order that went back (024 US8). */
    Released("released"),
    ReferenceUsed("reference_used"),
    SaleUnknown("sale_unknown"),
    PhotoDiffers("photo_differs"),
    NotNeeded("not_needed"),
    VoidLive("void_live"),
    CodeUsed("code_used"),
    CodeExpired("code_expired"),
    Invalid("invalid"),
    AppOutdated("app_outdated"),
    Throttled("throttled"),
    AuditBroken("audit_broken"),
    OrderChanged("order_changed"),
    MachineTaken("machine_taken"),
    MachineRunning("machine_running"),
    StepNotPossible("step_not_possible"),
    RunsOpen("runs_open"),
    ReasonNeeded("reason_needed"),
    NotPaid("not_paid"),
    AlreadyReleased("already_released"),
    AlreadyPaid("already_paid"),
    Voided("voided"),
    PhotosLocked("photos_locked"),
    PhotoChanged("photo_changed"),
    PhotosFull("photos_full"),
    PhotoNeeded("photo_needed"),
    OutOfStock("out_of_stock"),
    Unknown(""),
    ;

    companion object {
        private val byWire = entries.associateBy { it.wire }

        fun of(wire: String?): ErrorCode = byWire[wire]?.takeUnless { it == Unknown } ?: Unknown
    }
}

const val API_VERSION_HEADER = "X-Wattlark-Api"
const val NOW_HEADER = "X-Wattlark-Now"
const val THROUGH_HEADER = "X-Wattlark-Through"
private const val APP_PATH = "/v1/app"
val SUPPORTED_API_VERSIONS = setOf("1")

/** Raised for any response without a supported [API_VERSION_HEADER], before its body is read. */
class UnsupportedApiException(val version: String?) :
    IOException(if (version == null) "The server sent no API version" else "The server speaks API version $version")

/** Refuses every response from a server whose API version this app does not support (FR-020). */
class ApiVersionCheck : Interceptor {
    override fun intercept(chain: Interceptor.Chain): HttpResponse {
        val response = chain.proceed(chain.request())
        val version = response.header(API_VERSION_HEADER)?.trim()
        // Whatever says so, there is no app to get: that answer is known without a version (031).
        val hasNoApp = version == null && response.code == 404 && chain.request().url.encodedPath.endsWith(APP_PATH)
        if (version !in SUPPORTED_API_VERSIONS && !hasNoApp) {
            response.close()
            throw UnsupportedApiException(version)
        }
        return response
    }
}

/** Hands the server's time in every answer to [heard]. */
class ServerTime(private val heard: (Long) -> Unit) : Interceptor {
    override fun intercept(chain: Interceptor.Chain): HttpResponse =
        chain.proceed(chain.request()).also { answer ->
            answer.header(NOW_HEADER)?.trim()?.toLongOrNull()?.let(heard)
        }
}

/** Runs [call] and maps every outcome; for endpoints answering 204, use [apiCallNoContent]. */
suspend fun <T : Any> apiCall(call: suspend () -> Response<T>): ApiResult<T> =
    mapped(call) { it ?: throw SerializationException("The server sent an empty body") }

suspend fun apiCallNoContent(call: suspend () -> Response<Unit>): ApiResult<Unit> = mapped(call) { }

private suspend fun <B, T> mapped(call: suspend () -> Response<B>, body: (B?) -> T): ApiResult<T> =
    try {
        val response = call()
        if (response.isSuccessful) {
            ApiResult.Ok(body(response.body()), response.headers()[THROUGH_HEADER]?.trim()?.toLongOrNull())
        } else {
            refusal(response)
        }
    } catch (e: CancellationException) {
        throw e
    } catch (e: UnsupportedApiException) {
        ApiResult.UnsupportedApi(e.message.orEmpty())
    } catch (e: SerializationException) {
        ApiResult.UnsupportedApi(e.message.orEmpty())
    } catch (e: IOException) {
        if (e.isUntrusted()) ApiResult.Untrusted(e) else ApiResult.Unreachable(e)
    }

private fun refusal(response: Response<*>): ApiResult<Nothing> {
    if (response.code() == 426) return ApiResult.AppOutdated
    val body = response.errorBody()?.use { it.string() }
        ?.let { runCatching { ApiJson.parseToJsonElement(it).jsonObject }.getOrNull() }
    return refusalOf(response.code(), body).copy(retryAfterSeconds = response.headers()["Retry-After"]?.trim()?.toLongOrNull())
}

/** A refusal from the contract's error [body], also when it is one result among others. */
fun refusalOf(status: Int, body: JsonObject?): ApiResult.Refused {
    val error = body?.let { runCatching { ApiJson.decodeFromJsonElement<ErrorBody>(it) }.getOrNull() }
    return ApiResult.Refused(status, ErrorCode.of(error?.code), error?.message, error?.errors.orEmpty(), body = body)
}

/** A pin or host mismatch, also when OkHttp went on to try another address and kept it suppressed. */
private fun Throwable.isUntrusted(): Boolean =
    this is SSLPeerUnverifiedException ||
        (this is SSLHandshakeException && generateSequence<Throwable>(this) { it.cause }.any { it is CertificateException }) ||
        cause?.isUntrusted() == true ||
        suppressed.any { it.isUntrusted() }
