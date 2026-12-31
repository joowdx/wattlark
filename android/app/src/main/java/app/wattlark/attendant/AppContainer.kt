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
import app.wattlark.attendant.api.SignIn
import app.wattlark.attendant.api.SignInRequest
import app.wattlark.attendant.api.Standing
import app.wattlark.attendant.api.apiCall
import app.wattlark.attendant.api.apiCallNoContent
import app.wattlark.attendant.api.receiptPhoto
import app.wattlark.attendant.api.refusalOf
import app.wattlark.attendant.api.servicePhoto
import app.wattlark.attendant.contact.ServerContact
import app.wattlark.attendant.contact.ServerState
import app.wattlark.attendant.device.DeviceStore
import app.wattlark.attendant.device.DisplayStore
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.lock.AppLock
import app.wattlark.attendant.lock.KeystorePinKey
import app.wattlark.attendant.lock.OfflineSignIn
import app.wattlark.attendant.lock.PinKey
import app.wattlark.attendant.lock.PinStore
import app.wattlark.attendant.pay.PaymentMethodList
import app.wattlark.attendant.photos.PhotoChanges
import app.wattlark.attendant.photos.PhotoFiles
import app.wattlark.attendant.photos.PhotoList
import app.wattlark.attendant.photos.PhotoSender
import app.wattlark.attendant.photos.PhotoStore
import app.wattlark.attendant.photos.ReceiptPhoto
import app.wattlark.attendant.photos.ReceiptRecorder
import app.wattlark.attendant.photos.RecordedWithPhoto
import app.wattlark.attendant.photos.SentPhotos
import app.wattlark.attendant.photos.ServicePhoto
import app.wattlark.attendant.photos.ServicePhotoList
import app.wattlark.attendant.photos.ServicePhotoRecorder
import app.wattlark.attendant.photos.ServicePhotoStore
import app.wattlark.attendant.photos.ShownPhotos
import app.wattlark.attendant.photos.SmallPhotos
import app.wattlark.attendant.queue.OrderNumbers
import app.wattlark.attendant.queue.ShownQueue
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.FollowedAnswer
import app.wattlark.attendant.records.FollowedSetup
import app.wattlark.attendant.records.KeptRecord
import app.wattlark.attendant.records.MadeClock
import app.wattlark.attendant.records.RecordStore
import app.wattlark.attendant.records.Recorded
import app.wattlark.attendant.records.Recorder
import app.wattlark.attendant.records.Seller
import app.wattlark.attendant.records.SendWork
import app.wattlark.attendant.records.Sender
import app.wattlark.attendant.records.ShopCache
import app.wattlark.attendant.records.ShopDb
import app.wattlark.attendant.records.ShownFigures
import app.wattlark.attendant.records.SystemTabletClock
import app.wattlark.attendant.records.TabletClock
import app.wattlark.attendant.records.WaitingSales
import app.wattlark.attendant.records.newRecordKey
import app.wattlark.attendant.records.photo
import app.wattlark.attendant.session.ServerSession
import app.wattlark.attendant.session.SessionHolder
import app.wattlark.attendant.session.SessionState
import app.wattlark.attendant.shop.ShopIcons
import app.wattlark.attendant.update.AndroidInstaller
import app.wattlark.attendant.update.AndroidPackages
import app.wattlark.attendant.update.AppUpdate
import app.wattlark.attendant.update.Installer
import app.wattlark.attendant.update.Packages
import app.wattlark.attendant.update.UpdateDownload
import app.wattlark.attendant.update.UpdateStore
import java.io.File
import java.io.IOException
import java.security.GeneralSecurityException
import java.util.concurrent.ConcurrentHashMap
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.NonCancellable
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
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull
import retrofit2.Response

/** What the attendant is putting together and has not recorded. */
enum class Unfinished { Sale, AddOns }

/** Hand-wired app objects (research R11: no DI framework). */
class AppContainer(
    val deviceStore: DeviceStore,
    val displayStore: DisplayStore,
    val records: RecordStore,
    photoList: PhotoList,
    photoFiles: PhotoFiles,
    servicePhotoList: ServicePhotoList,
    servicePhotoFiles: PhotoFiles,
    smallPhotoFiles: PhotoFiles,
    val tablet: TabletClock,
    pinKey: PinKey,
    updateStore: UpdateStore,
    updateDownload: UpdateDownload,
    packages: Packages,
    installer: Installer,
    val appVersion: Int = BuildConfig.VERSION_CODE,
    private val scope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.Default),
) {
    constructor(context: Context) : this(context, ShopDb(context))

    private constructor(context: Context, db: ShopDb) :
        this(
            DeviceStore(context),
            DisplayStore(context),
            db,
            db,
            PhotoFiles(context, "photos"),
            db,
            PhotoFiles(context, "service-photos"),
            PhotoFiles(context, "small-photos"),
            SystemTabletClock(context),
            KeystorePinKey,
            UpdateStore(context),
            UpdateDownload(File(context.filesDir, "update")),
            AndroidPackages(context),
            AndroidInstaller(context),
        )

    val session = SessionHolder(deviceStore, scope)
    val lock = AppLock(session, tablet, scope)
    val clock = MadeClock(records, tablet, scope)
    val cache = ShopCache(records, clock)
    val contact = ServerContact(scope, records.records.map(::waitingHere), tablet::elapsedMs, ::makeContact)

    /** Every record that is still on this tablet, those of earlier enrolments too. */
    val stillKept: Flow<Int> = records.records.map { it.size }.distinctUntilChanged()

    val photos = PhotoStore(photoFiles, photoList, clock)
    private val servicePhotos = ServicePhotoStore(servicePhotoFiles, servicePhotoList, clock)

    /** The photos that the server does not have yet, of receipts and of services. */
    val photosWaiting: Flow<Int> = combine(photos.kept, servicePhotos.kept) { receipts, services -> receipts.size + services.size }

    val figures = ShownFigures(cache, records, clock)
    val waitingSales = WaitingSales(records, clock)

    val paymentMethods = PaymentMethodList(cache) { call { paymentMethods() } }

    val shopIcons = ShopIcons(cache) { version -> call { shopIcon(version) } }

    val orderNumbers = OrderNumbers(cache, records) {
        val token = deviceStore.deviceToken().orEmpty()
        call { orderNumbers(token) }
    }
    private val keptSetup = FollowedSetup(cache) { call { catalogue() } }
    private val keptQueue = FollowedAnswer(cache, Answer.InQueue, Queue::revision) { call { queue() } }
    private val keptReleased = FollowedAnswer(cache, Answer.Released, ReleasedOrders::releasedRevision) { call { releasedOrders() } }

    val offlineSignIn = OfflineSignIn(deviceStore, tablet)
    val pins = PinStore(deviceStore, pinKey)
    val serverSession = ServerSession(session, deviceStore, offlineSignIn, pins, ::forgetDevice)

    private val unfinished = MutableStateFlow(emptySet<Unfinished>())

    /** Something is not recorded, which another attendant's sign-in or an update of the app would clear. */
    val hasUnfinished: Boolean get() = unfinished.value.isNotEmpty()

    fun mark(what: Unfinished, isThere: Boolean) = unfinished.update { if (isThere) it + what else it - what }

    val update = AppUpdate(
        packages,
        installer,
        updateStore,
        updateDownload,
        saleIsOpen = unfinished.map { it.isNotEmpty() }.distinctUntilChanged(),
        enrolled = { deviceStore.server.first() },
        api = { server -> AttendantApi.create(server.host, server.port, server.pin, appVersion, { null }, clock::heard, UPDATE_READ_SECONDS) },
        scope,
    )

    /** Also while the session has no token of the server. */
    val serverIsAway: Flow<Boolean> = combine(contact.state, session.state, ::isAway).distinctUntilChanged()

    val queue = ShownQueue(cache, records, clock, serverIsAway)

    private val isConnected = combine(serverIsAway, session.state) { away, state -> !away && state is SessionState.Active }.distinctUntilChanged()
    private val smallPhotos = SmallPhotos(smallPhotoFiles, queue.orders, isConnected, clock) { id -> call { smallSoldPhoto(id) } }
    val shownPhotos = ShownPhotos(servicePhotos, smallPhotos, isConnected) { id -> call { soldPhoto(id) } }

    private val recorder = Recorder(records, tablet, clock, cache, scope, ::isAway) { request ->
        val token = deviceStore.deviceToken().orEmpty()
        call { sendRecords(token, request) }
    }

    private val receiptRecorder = ReceiptRecorder(photos, scope, recorder::record)
    private val servicePhotoRecorder = ServicePhotoRecorder(servicePhotos, scope)

    val photoChanges = PhotoChanges(servicePhotos, scope, tablet::elapsedMs) { change, key ->
        seller()?.let { recorder.record(it, change, key) } ?: nobodySignedIn()
    }

    private val sender = Sender(records, clock, cache) { enrolment, request ->
        apiCall { sendingApi(enrolment.server).sendRecords(enrolment.token, request) }
            .also { if (it !is ApiResult.Ok) contact.tryNow() }
    }

    private val photoSender = PhotoSender(
        records,
        listOf(
            SentPhotos(photos) { enrolment, key, jpeg ->
                apiCallNoContent { sendingApi(enrolment.server).sendReceiptPhoto(enrolment.token, receiptPhoto(key, jpeg, photos.text(key))) }
            },
            SentPhotos(servicePhotos) { enrolment, key, jpeg ->
                apiCallNoContent { sendingApi(enrolment.server).sendServicePhoto(enrolment.token, servicePhoto(key, jpeg)) }
            },
        ),
    )

    val screen: Flow<Screen> = combine(deviceStore.server, session.state, ::screenOf).distinctUntilChanged()

    private var connection: Pair<ServerAddress, AttendantApi>? = null
    private val sending = ConcurrentHashMap<ServerAddress, AttendantApi>()

    /** The API on [server]; also used during enrolment, before the address is stored. */
    @Synchronized
    fun apiFor(server: ServerAddress): AttendantApi =
        connection?.takeIf { it.first == server }?.second
            ?: AttendantApi.create(server.host, server.port, server.pin, appVersion, session::token, clock::heard)
                .also { connection = server to it }

    /** Without the session: what waits is sent for whoever made it, and maybe to an earlier server. */
    private fun sendingApi(server: ServerAddress) = sending.getOrPut(server) { apiWith(server, token = null) }

    private fun apiWith(server: ServerAddress, token: String?) =
        AttendantApi.create(server.host, server.port, server.pin, appVersion, sessionToken = { token }, clock::heard)

    /**
     * Calls the enrolled server for the attendant. Any 401 ends the session with the server's reason;
     * `revoked` and `not_enrolled` also forget the phone's enrolment, so the app returns to enrolment.
     * After 426 and `audit_broken` the bar is brought up to date at once. A session without a token, or
     * whose token the server gave up for another sign-in here, goes on as if the server was away until
     * the next contact brings one.
     */
    suspend fun <T : Any> call(request: suspend AttendantApi.() -> Response<T>): ApiResult<T> {
        val asked = session.active
        if (asked.hasNoToken()) return noToken()
        val result = ask(asked, request)
        if (asked == null || (result as? ApiResult.Refused)?.code != ErrorCode.Replaced) return result
        contact.tryNow()
        return noToken()
    }

    /** Whoever is signed in stays so, whatever the answer says of the one who is signing in. */
    suspend fun signIn(phoneToken: String, request: SignInRequest): ApiResult<SignIn> = ask(asked = null) { signIn(phoneToken, request) }

    private suspend fun <T : Any> ask(asked: SessionState.Active?, request: suspend AttendantApi.() -> Response<T>): ApiResult<T> {
        val api = enrolledApi()
        return apiCall { api.request() }.also { observe(it, asked) }
    }

    private fun noToken() = ApiResult.Unreachable(IOException("The session has no token now"))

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

    /** The same for money, with the [photo] of its receipt when [money] notes one. */
    suspend fun record(money: Entry, photo: ReceiptPhoto?): RecordedWithPhoto = record(money, photo, newRecordKey())

    /** The same for a sale, with the [photos] of what is sold (021). */
    suspend fun record(sale: Entry.SaleMade, receipt: ReceiptPhoto?, photos: List<ServicePhoto>): RecordedWithPhoto =
        if (photos.isEmpty()) record(sale, receipt) else servicePhotoRecorder.record(sale, photos) { made, key -> record(made, receipt, key) }

    private suspend fun record(money: Entry, photo: ReceiptPhoto?, key: String): RecordedWithPhoto {
        val seller = seller() ?: return RecordedWithPhoto(nobodySignedIn(), photoLost = false)
        if (photo == null || money.photo == null) return RecordedWithPhoto(recorder.record(seller, money, key), photoLost = false)
        return receiptRecorder.record(seller, money, photo, key)
    }

    private fun seller() = session.active?.let { Seller(it.signInId, it.user) }

    private fun nobodySignedIn() = Recorded.Refused(refusalOf(401, body = null))

    /** Tells the server at once when it is there, without a long wait for it, else at a later contact. */
    suspend fun signOut() {
        val ending = session.active ?: return
        val told = if (isAway()) null else withTimeoutOrNull(SIGN_OUT_LIMIT) {
            val api = enrolledApi()
            apiCallNoContent { api.signOut() }.also { observe(it, ending) }
        }
        if (told !is ApiResult.Ok) ending.token?.let { serverSession.endLater(it) }
        session.end(ErrorCode.SignedOut, of = ending)
    }

    fun isAway() = isAway(contact.state.value, session.state.value)

    private fun isAway(server: ServerState, session: SessionState) =
        server is ServerState.Away || (session as? SessionState.Active).hasNoToken()

    private fun SessionState.Active?.hasNoToken() = this != null && token == null

    /** Keeps [enrolment] in the list of records first, so that no record is ever without one. */
    suspend fun enrol(server: ServerAddress, enrolment: Enrolment) {
        records.enrol(enrolment.phoneId, enrolment.phoneToken, enrolment.shop, server)
        cache.clear()
        // Once the device is enrolled its page closes, and with it the scope of this call.
        withContext(NonCancellable) {
            deviceStore.enrol(server, enrolment)
            update.forget()
        }
        records.enrolments().filter { it.phoneId != enrolment.phoneId }.forEach { records.forget(it) }
    }

    /**
     * While this runs, asks the server whether it is there, as long as the tablet is enrolled, and sends
     * what waits, enrolled or not.
     */
    suspend fun keepContact() = coroutineScope {
        launch { sender.keepSending() }
        launch { photoSender.keepSending() }
        launch { smallPhotos.keepUpToDate() }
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
        smallPhotos.bringUpToDate()
    }

    /** Without those of an earlier enrolment: its server may be gone for good. */
    private suspend fun waitingHere(all: List<KeptRecord>): Int {
        val current = records.enrolments().lastOrNull()?.id
        return all.count { it.enrolmentId == current }
    }

    /** Not a use of the app by the attendant, so it does not keep the app from locking. */
    private suspend fun makeContact(onScreen: Boolean = true): ApiResult<Standing> {
        val waiting = waitingHere(records.records.first())
        val token = deviceStore.deviceToken().orEmpty()
        val server = enrolledServer()
        val api = apiFor(server)
        val asked = session.active
        return apiCall { api.contact(token, ContactRequest(waiting, onScreen, signInId = asked?.signInId)) }.also {
            // Also an answer that this app is too old: then it is needed most.
            if (it !is ApiResult.Unreachable && it !is ApiResult.Untrusted) scope.launch { update.checkWhenDue() }
            if (it is ApiResult.Ok) scope.launch {
                serverSession.follow(it.value, asked, api, token)
                serverSession.endOld { old -> apiWith(server, old) }
                if (session.token != null) refresh(it.value)
            }
        }
    }

    /** Asks for what changed since it was kept. */
    private suspend fun refresh(standing: Standing) {
        paymentMethods.follow(standing.methodsRevision)
        orderNumbers.fill()
        keptSetup.follow(standing.setupRevision)
        keptQueue.follow(standing.queueRevision)
        keptReleased.follow(standing.releasedRevision)
    }

    /** For an attendant who asks: what the machines do changes without a new contact. */
    suspend fun refreshQueue() {
        refreshInQueue()
        keptReleased.refresh()
    }

    suspend fun refreshInQueue() = keptQueue.refresh()

    /** Drops the enrolment and the session; the app shows the enrolment screen with [reason]. */
    suspend fun forgetDevice(reason: ErrorCode) {
        deviceStore.forget()
        synchronized(this) { connection = null }
        session.end(reason)
    }

    private suspend fun observe(result: ApiResult<*>, asked: SessionState.Active?) {
        val barIsOld = result is ApiResult.AppOutdated || result is ApiResult.Refused && result.code == ErrorCode.AuditBroken
        if (barIsOld) contact.tryNow() else serverSession.observe(result, asked)
    }

    private suspend fun enrolledApi(): AttendantApi = apiFor(enrolledServer())

    private suspend fun enrolledServer() = checkNotNull(deviceStore.server.first()) { "This phone is not enrolled" }

    private companion object {
        val SIGN_OUT_LIMIT = 3.seconds

        /** The first time, the server reads its whole app before it answers. */
        const val UPDATE_READ_SECONDS = 30L
    }
}

class AttendantApplication : Application() {
    val container: AppContainer by lazy { AppContainer(this) }

    override fun onCreate() {
        super.onCreate()
        SendWork.schedule(this)
    }
}
