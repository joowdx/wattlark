package app.wattlark.attendant

import android.app.Application
import android.content.Context
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.AttendantApi
import app.wattlark.attendant.api.apiCall
import app.wattlark.attendant.api.apiCallNoContent
import app.wattlark.attendant.device.DeviceStore
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.session.SessionHolder
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.first
import retrofit2.Response

/** Hand-wired app objects (research R11: no DI framework). */
class AppContainer(context: Context) {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)

    val deviceStore = DeviceStore(context)
    val session = SessionHolder(scope)

    private var connection: Pair<ServerAddress, AttendantApi>? = null

    /** The API on [server]; also used during enrolment, before the address is stored. */
    @Synchronized
    fun apiFor(server: ServerAddress): AttendantApi =
        connection?.takeIf { it.first == server }?.second
            ?: AttendantApi.create(server.host, server.port, server.pin, BuildConfig.VERSION_CODE, session::token)
                .also { connection = server to it }

    /** Calls the enrolled server; any 401 ends the session with the server's reason. */
    suspend fun <T : Any> call(request: suspend AttendantApi.() -> Response<T>): ApiResult<T> {
        val api = enrolledApi()
        return apiCall { api.request() }.also(session::observe)
    }

    suspend fun callNoContent(request: suspend AttendantApi.() -> Response<Unit>): ApiResult<Unit> {
        val api = enrolledApi()
        return apiCallNoContent { api.request() }.also(session::observe)
    }

    private suspend fun enrolledApi(): AttendantApi =
        apiFor(checkNotNull(deviceStore.server.first()) { "This phone is not enrolled" })
}

class AttendantApplication : Application() {
    val container: AppContainer by lazy { AppContainer(this) }
}
