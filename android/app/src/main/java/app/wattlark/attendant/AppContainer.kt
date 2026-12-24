package app.wattlark.attendant

import android.app.Application
import android.content.Context
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.AttendantApi
import app.wattlark.attendant.api.ContactRequest
import app.wattlark.attendant.api.Enrolment
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.Queue
import app.wattlark.attendant.api.ReleasedOrders
import app.wattlark.attendant.api.ResumeRequest
import app.wattlark.attendant.api.SignIn
import app.wattlark.attendant.api.Standing
import app.wattlark.attendant.api.apiCall
import app.wattlark.attendant.api.apiCallNoContent
import app.wattlark.attendant.api.receiptPhoto
import app.wattlark.attendant.api.refusalOf
import app.wattlark.attendant.contact.ServerContact
import app.wattlark.attendant.contact.ServerState
import app.wattlark.attendant.device.DeviceStore
import app.wattlark.attendant.device.DisplayStore
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.lock.OfflineSignIn
import app.wattlark.attendant.pay.PaymentMethodList
import app.wattlark.attendant.photos.PhotoFiles
import app.wattlark.attendant.photos.PhotoList
import app.wattlark.attendant.photos.PhotoSender
import app.wattlark.attendant.photos.PhotoStore
import app.wattlark.attendant.photos.ReceiptPhoto
import app.wattlark.attendant.photos.ReceiptRecorder
import app.wattlark.attendant.photos.RecordedWithPhoto
import app.wattlark.attendant.queue.OrderNumbers
import app.wattlark.attendant.queue.ShownQueue
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.FollowedAnswer
import app.wattlark.attendant.records.KeptRecord
import app.wattlark.attendant.records.MadeClock
import app.wattlark.attendant.records.RecordStore
import app.wattlark.attendant.records.Recorded
import app.wattlark.attendant.records.Recorder
import app.wattlark.attendant.records.SendWork
import app.wattlark.attendant.records.Seller
import app.wattlark.attendant.records.Sender
import app.wattlark.attendant.records.ShopCache
import app.wattlark.attendant.records.ShopDb
import app.wattlark.attendant.records.ShownFigures
import app.wattlark.attendant.records.SystemTabletClock
import app.wattlark.attendant.records.TabletClock
import app.wattlark.attendant.records.WaitingSales
import app.wattlark.attendant.session.SessionHolder
import app.wattlark.attendant.session.SessionState
import java.io.IOException
import java.security.GeneralSecurityException
import java.util.concurrent.ConcurrentHashMap
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.withTimeoutOrNull
import retrofit2.Response

/** Hand-wired app objects (research R11: no DI framework). */
class AppContainer(
    val deviceStore: DeviceStore,
    val displayStore: DisplayStore,
    val records: RecordStore,
    photoList: PhotoList,
    photoFiles: PhotoFiles,
    private val tablet: TabletClock,
    val appVersion: Int = BuildConfig.VERSION_CODE,
    private val scope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.Default),
) {
    constructor(context: Context) : this(context, ShopDb(context))

    private constructor(context: Context, db: ShopDb) :
        this(DeviceStore(context), DisplayStore(context), db, db, PhotoFiles(context), SystemTabletClock(context))

    val session = SessionHolder(scope)
    val clock = MadeClock(records, tablet, scope)
    val cache = ShopCache(records, clock)
    val contact = ServerContact(scope, records.records.map(::waitingHere), tablet::elapsedMs, ::makeContact)

    /** Every record that is still on this tablet, those of earlier enrolments too. */
    val stillKept: Flow<Int> = records.records.map { it.size }.distinctUntilChanged()

    val photos = PhotoStore(photoFiles, photoList, clock)

    val figures = ShownFigures(cache, records, clock)
    val waitingSales = WaitingSales(records, clock)

    val paymentMethods = PaymentMethodList(cache) { call { paymentMethods() } }

    val orderNumbers = OrderNumbers(cache, records) {
        val token = deviceStore.deviceToken().orEmpty()
        call { orderNumbers(token) }
    }
    private val keptQueue = FollowedAnswer(cache, Answer.InQueue, Queue::revision) { call { queue() } }
    private val keptReleased = FollowedAnswer(cache, Answer.Released, ReleasedOrders::releasedRevision) { call { releasedOrders() } }

    val offlineSignIn = OfflineSignIn(deviceStore, tablet)

    /** Also until a session that began without the server has the server's token. */
    val serverIsAway: Flow<Boolean> = combine(contact.state, session.state, ::isAway).distinctUntilChanged()

    val queue = ShownQueue(cache, records, clock, serverIsAway)

    private val recorder = Recorder(records, tablet, clock, cache, scope, ::isAway) { request ->
        val token = deviceStore.deviceToken().orEmpty()
        call { sendRecords(token, request) }
    }

    private val receiptRecorder = ReceiptRecorder(photos, scope, recorder::record)

    private val sender = Sender(records, clock, cache) { enrolment, request ->
        apiCall { sendingApi(enrolment.server).sendRecords(enrolment.token, request) }
            .also { if (it !is ApiResult.Ok) contact.tryNow() }
    }

    private val photoSender = PhotoSender(records, photos) { enrolment, key, jpeg ->
        apiCallNoContent { sendingApi(enrolment.server).sendReceiptPhoto(enrolment.token, receiptPhoto(key, jpeg)) }
    }

    val screen: Flow<Screen> = combine(deviceStore.server, session.state, ::screenOf).distinctUntilChanged()

    private var connection: Pair<ServerAddress, AttendantApi>? = null
    private val resuming = Mutex()
    private val sending = ConcurrentHashMap<ServerAddress, AttendantApi>()

    /** The API on [server]; also used during enrolment, before the address is stored. */
    @Synchronized
    fun apiFor(server: ServerAddress): AttendantApi =
        connection?.takeIf { it.first == server }?.second
            ?: AttendantApi.create(server.host, server.port, server.pin, appVersion, session::token, clock::heard)
                .also { connection = server to it }

    /** Without the session: what waits is sent for whoever made it, and maybe to an earlier server. */
    private fun sendingApi(server: ServerAddress) = sending.getOrPut(server) {
        AttendantApi.create(server.host, server.port, server.pin, appVersion, sessionToken = { null }, clock::heard)
    }

    /**
     * Calls the enrolled server. Any 401 ends the session with the server's reason; `revoked` and
     * `not_enrolled` also forget the phone's enrolment, so the app returns to enrolment. After 426 and
     * `audit_broken` the bar is brought up to date at once. For a session without a token the server is
     * not reached, and nothing is asked.
     */
    suspend fun <T : Any> call(request: suspend AttendantApi.() -> Response<T>): ApiResult<T> {
        if (session.active.hasNoToken()) return ApiResult.Unreachable(IOException("The session has no token yet"))
        val api = enrolledApi()
        return apiCall { api.request() }.also { observe(it) }
    }

    /** Keeps what the attendant needs to sign in without the server the next time. */
    fun rememberSignIn(username: String, password: String, signIn: SignIn) = scope.launch {
        try {
            offlineSignIn.remember(username, password, signIn)
        } catch (_: IOException) {
            // No room: the next sign-in needs the server again.
        } catch (_: GeneralSecurityException) {
            // No Keystore: the same.
        }
    }

    /** Records [entry] for the signed-in attendant, whether or not the server is there. */
    suspend fun record(entry: Entry): Recorded = seller()?.let { recorder.record(it, entry) } ?: nobodySignedIn()

    /** The same for a sale with the photo of its receipt. */
    suspend fun record(sale: Entry.SaleMade, photo: ReceiptPhoto): RecordedWithPhoto =
        seller()?.let { receiptRecorder.record(it, sale, photo) } ?: RecordedWithPhoto(nobodySignedIn(), photoKept = false)

    private fun seller() = session.active?.let { Seller(it.signInId, it.user) }

    private fun nobodySignedIn() = Recorded.Refused(refusalOf(401, body = null))

    /** Tells the server when it is there; the tablet does not wait long for it. */
    suspend fun signOut() {
        if (!isAway()) {
            withTimeoutOrNull(SIGN_OUT_LIMIT) {
                val api = enrolledApi()
                observe(apiCallNoContent { api.signOut() })
            }
        }
        session.end(ErrorCode.SignedOut)
    }

    fun isAway() = isAway(contact.state.value, session.state.value)

    private fun isAway(server: ServerState, session: SessionState) =
        server is ServerState.Away || (session as? SessionState.Active).hasNoToken()

    private fun SessionState.Active?.hasNoToken() = this != null && token == null

    /** Keeps [enrolment] in the list of records first, so that no record is ever without one. */
    suspend fun enrol(server: ServerAddress, enrolment: Enrolment) {
        records.enrol(enrolment.phoneId, enrolment.phoneToken, enrolment.shop, server)
        cache.clear()
        deviceStore.enrol(server, enrolment)
        records.enrolments().filter { it.phoneId != enrolment.phoneId }.forEach { records.forget(it) }
    }

    /**
     * While this runs, asks the server whether it is there, as long as the tablet is enrolled, and sends
     * what waits, enrolled or not.
     */
    suspend fun keepContact() = coroutineScope {
        launch { sender.keepSending() }
        launch { photoSender.keepSending() }
        launch { contact.state.collect { if (it == ServerState.Sending) sender.tryNow() } }
        launch { serverIsAway.collect { away -> if (!away) photoSender.tryNow() } }
        deviceStore.server.map { it != null }.distinctUntilChanged().collectLatest { enrolled ->
            if (!enrolled) return@collectLatest
            contact.start()
            try {
                awaitCancellation()
            } finally {
                contact.stop()
            }
        }
    }

    /** The job's one try while the app is closed; what is left goes with the next one. */
    suspend fun sendInBackground() {
        if (deviceStore.server.first() != null) makeContact(onScreen = false)
        sender.sendWaiting()
        photoSender.sendWaiting()
    }

    /** Without those of an earlier enrolment: its server may be gone for good. */
    private suspend fun waitingHere(all: List<KeptRecord>): Int {
        val current = records.enrolments().lastOrNull()?.id
        return all.count { it.enrolmentId == current }
    }

    /** Not a use of the app by the attendant, so it neither ends the session nor blocks a screen. */
    private suspend fun makeContact(onScreen: Boolean = true): ApiResult<Standing> {
        val waiting = waitingHere(records.records.first())
        val token = deviceStore.deviceToken().orEmpty()
        val api = enrolledApi()
        return apiCall { api.contact(token, ContactRequest(waiting, onScreen, signInId = session.active?.signInId)) }
            .also { if (it is ApiResult.Ok) scope.launch { follow(it.value, api, token) } }
    }

    private suspend fun follow(standing: Standing, api: AttendantApi, phoneToken: String) {
        resumeSession(api, phoneToken)
        if (session.token == null) return
        paymentMethods.follow(standing.methodsRevision)
        orderNumbers.fill()
        keptQueue.follow(standing.queueRevision)
        keptReleased.follow(standing.releasedRevision)
    }

    /** Exchanges the key of a sign-in without the server for a session; tried again at the next contact. */
    private suspend fun resumeSession(api: AttendantApi, phoneToken: String) {
        val signIn = session.active ?: return
        val key = signIn.signInKey ?: return
        if (!resuming.tryLock()) return
        try {
            val result = apiCall { api.resumeSession(phoneToken, ResumeRequest(signIn.signInId, key)) }
            when {
                result is ApiResult.Ok -> session.resume(signIn.signInId, result.value.sessionToken)
                result is ApiResult.Refused && result.status == 401 && session.active?.signInId == signIn.signInId -> {
                    forgetSignIn(signIn.signInId)
                    observe(result)
                }
            }
        } finally {
            resuming.unlock()
        }
    }

    private suspend fun forgetSignIn(id: String) = try {
        offlineSignIn.forget(id)
    } catch (_: IOException) {
        // No room; its key opens nothing on the server anyway.
    }

    /** Drops the enrolment and the session; the app shows the enrolment screen with [reason]. */
    suspend fun forgetDevice(reason: ErrorCode) {
        deviceStore.forget()
        synchronized(this) { connection = null }
        session.end(reason)
    }

    private suspend fun observe(result: ApiResult<*>) {
        when {
            result is ApiResult.AppOutdated || result is ApiResult.Refused && result.code == ErrorCode.AuditBroken -> contact.tryNow()
            result is ApiResult.Refused && result.status == 401 && result.code in DEVICE_ENDED -> forgetDevice(result.code)
            else -> {
                val signIn = session.active?.signInId
                session.observe(result)
                if (signIn != null && result is ApiResult.Refused && result.code in SIGN_IN_ENDED) forgetSignIn(signIn)
            }
        }
    }

    private suspend fun enrolledApi(): AttendantApi =
        apiFor(checkNotNull(deviceStore.server.first()) { "This phone is not enrolled" })

    private companion object {
        val SIGN_OUT_LIMIT = 3.seconds

        /** After these the attendant's old password opens nothing here either. */
        val SIGN_IN_ENDED = setOf(ErrorCode.PasswordReset, ErrorCode.Disabled)
    }
}

class AttendantApplication : Application() {
    val container: AppContainer by lazy { AppContainer(this) }

    override fun onCreate() {
        super.onCreate()
        SendWork.schedule(this)
    }
}
