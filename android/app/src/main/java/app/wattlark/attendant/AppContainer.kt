package app.wattlark.attendant

import android.app.Application
import android.content.Context
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.AttendantApi
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.apiCall
import app.wattlark.attendant.api.apiCallNoContent
import app.wattlark.attendant.device.DeviceStore
import app.wattlark.attendant.device.DisplayStore
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.session.SessionHolder
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.first
import retrofit2.Response

/** Hand-wired app objects (research R11: no DI framework). */
class AppContainer(
    val deviceStore: DeviceStore,
    val displayStore: DisplayStore,
    val appVersion: Int = BuildConfig.VERSION_CODE,
    scope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.Default),
) {
    constructor(context: Context) : this(DeviceStore(context), DisplayStore(context))

    val session = SessionHolder(scope)

    private val block = MutableStateFlow<Block?>(null)

    val screen: Flow<Screen> = combine(deviceStore.server, session.state, block, ::screenOf).distinctUntilChanged()

    private var connection: Pair<ServerAddress, AttendantApi>? = null

    /** The API on [server]; also used during enrolment, before the address is stored. */
    @Synchronized
    fun apiFor(server: ServerAddress): AttendantApi =
        connection?.takeIf { it.first == server }?.second
            ?: AttendantApi.create(server.host, server.port, server.pin, appVersion, session::token)
                .also { connection = server to it }

    /**
     * Calls the enrolled server. Any 401 ends the session with the server's reason; `revoked` and
     * `not_enrolled` also forget the phone's enrolment, so the app returns to enrolment. 426 and
     * `audit_broken` block the app.
     */
    suspend fun <T : Any> call(request: suspend AttendantApi.() -> Response<T>): ApiResult<T> {
        val api = enrolledApi()
        return apiCall { api.request() }.also { observe(it) }
    }

    suspend fun callNoContent(request: suspend AttendantApi.() -> Response<Unit>): ApiResult<Unit> {
        val api = enrolledApi()
        return apiCallNoContent { api.request() }.also { observe(it) }
    }

    /** Drops the enrolment and the session; the app shows the enrolment screen with [reason]. */
    suspend fun forgetDevice(reason: ErrorCode) {
        deviceStore.forget()
        synchronized(this) { connection = null }
        session.end(reason)
    }

    /** "Try again" on the recording-stopped screen; the next refusal blocks again. */
    fun clearBlock() {
        block.value = null
    }

    private suspend fun observe(result: ApiResult<*>) {
        when {
            result is ApiResult.AppOutdated -> block.value = Block.UpdateNeeded
            result is ApiResult.Refused && result.code == ErrorCode.AuditBroken -> block.value = Block.RecordingStopped
            result is ApiResult.Refused && result.status == 401 && result.code in DEVICE_ENDED -> forgetDevice(result.code)
            else -> session.observe(result)
        }
    }

    private suspend fun enrolledApi(): AttendantApi =
        apiFor(checkNotNull(deviceStore.server.first()) { "This phone is not enrolled" })
}

class AttendantApplication : Application() {
    val container: AppContainer by lazy { AppContainer(this) }
}
