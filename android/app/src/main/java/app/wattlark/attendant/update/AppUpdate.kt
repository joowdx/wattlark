package app.wattlark.attendant.update

import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.AttendantApi
import app.wattlark.attendant.api.apiCall
import app.wattlark.attendant.device.ServerAddress
import java.io.IOException
import kotlin.time.Duration.Companion.hours
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.Job
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.delay
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.transformLatest
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

/** What the page App update shows (031 data-model "Installing"). */
sealed interface UpdateState {
    /** What Install would install from here. */
    val ready: Verdict.Ready? get() = null

    /** The page was not opened yet. */
    data object Idle : UpdateState

    data object Checking : UpdateState

    data class Checked(val verdict: Verdict, val atMs: Long) : UpdateState {
        override val ready get() = verdict as? Verdict.Ready
    }

    data class SaleOpen(override val ready: Verdict.Ready) : UpdateState

    data class AllowInstalls(override val ready: Verdict.Ready) : UpdateState

    data class Downloading(override val ready: Verdict.Ready, val bytes: Long) : UpdateState

    /** The page was left during the download, so Android was not asked. */
    data class Downloaded(override val ready: Verdict.Ready) : UpdateState

    /** Android asks. */
    data class Handed(override val ready: Verdict.Ready) : UpdateState

    data class NotUpdated(override val ready: Verdict.Ready) : UpdateState

    data class Failed(override val ready: Verdict.Ready, val fault: Fault) : UpdateState
}

/**
 * Updates the app from the shop's server (031). It is the app's and not the page's, so a download goes on
 * while the attendant sells. Every way to Android goes through a fresh [verdict].
 */
@OptIn(ExperimentalCoroutinesApi::class)
class AppUpdate(
    private val packages: Packages,
    private val installer: Installer,
    private val store: UpdateStore,
    private val download: UpdateDownload,
    private val saleIsOpen: Flow<Boolean>,
    private val enrolled: suspend () -> ServerAddress?,
    private val api: (ServerAddress) -> AttendantApi,
    private val scope: CoroutineScope,
    private val now: () -> Long = System::currentTimeMillis,
) {
    private val installed by lazy { packages.installed() }
    val version: AppVersion get() = AppVersion.of(installed.code)

    private val _state = MutableStateFlow<UpdateState>(UpdateState.Idle)
    val state: StateFlow<UpdateState> = _state.asStateFlow()

    private val _isOpen = MutableStateFlow(false)

    /** The page lies over everything while this is true. */
    val isOpen: StateFlow<Boolean> = _isOpen.asStateFlow()

    @Volatile private var isOnScreen = false

    /** The server that was scanned at enrolment, before the app knows one. */
    @Volatile private var scanned: ServerAddress? = null

    /** What can be installed, for the dot. */
    val ready: Flow<Offer?> = store.kept.map { it.offer?.takeIf(::isNewer) }.distinctUntilChanged()

    val serverVersion: Flow<String?> = store.kept.map { it.server }.distinctUntilChanged()

    /** The same for the banner, which leaves room for a sale and for Later. */
    val banner: Flow<Offer?> = combine(store.kept, saleIsOpen) { kept, sale -> kept.takeUnless { sale } }.transformLatest { kept ->
        val left = (kept?.laterUntil ?: 0) - now()
        // More than a day is left only when the clock was set back.
        if (left in 1..DAY_MS) {
            emit(null)
            delay(left)
        }
        emit(kept?.offer?.takeIf(::isNewer))
    }.distinctUntilChanged()

    private val byItself = Mutex()
    private val tidied = scope.launch { tidy() }
    private var work: Job? = null
    private var wasOnScreen = false

    fun open(at: ServerAddress? = null) {
        val goesOn = at == scanned && _state.value.run { this is UpdateState.Downloading || this is UpdateState.Downloaded || this is UpdateState.Handed }
        scanned = at
        _isOpen.value = true
        if (!goesOn) check()
    }

    fun close() {
        if (_state.value is UpdateState.AllowInstalls) notNow()
        _isOpen.value = false
    }

    fun check() = start {
        show(UpdateState.Checked(ask(), now()))
    }

    /** From every state that offers it. */
    fun install() {
        val ready = _state.value.ready ?: return
        start { install(ready) }
    }

    fun cancel() {
        val ready = _state.value.ready ?: return
        start(shows = null) {
            download.erase()
            show(UpdateState.Checked(ready, now()))
        }
    }

    fun openSetting() = installer.openSetting()

    fun notNow() {
        val ready = _state.value.ready ?: return
        show(UpdateState.Checked(ready, now()))
        scope.launch { store.want(null) }
    }

    fun later() {
        scope.launch { store.later(until = now() + DAY_MS) }
    }

    fun leftApp() {
        isOnScreen = false
    }

    /** The app is on the screen: at its start, after Android's question or its setting, or from another app. */
    fun cameBack() {
        isOnScreen = true
        if (!wasOnScreen) scope.launch { goOnAfterRestart() }
        wasOnScreen = true
        val now = _state.value
        when {
            now is UpdateState.Handed -> show(UpdateState.NotUpdated(now.ready))
            now is UpdateState.AllowInstalls && installer.mayInstall() -> install()
        }
    }

    /** At a contact with the server. It asks at most once in 24 hours, and changes only the banner and the dot. */
    suspend fun checkWhenDue() = byItself.withLock {
        tidied.join()
        val last = store.kept.first().checkedAt
        if (last == null || now() - last !in 0..DAY_MS) checkNow()
    }

    internal suspend fun checkNow() {
        store.checked(at = now())
        ask(enrolled())
    }

    /** At another server nothing of this holds. */
    suspend fun forget() {
        work?.cancelAndJoin()
        scanned = null
        store.clear()
        download.erase()
        show(UpdateState.Idle)
    }

    private suspend fun install(ready: Verdict.Ready) {
        if (saleIsOpen.first()) return show(UpdateState.SaleOpen(ready))
        if (!installer.mayInstall()) {
            store.want(ready.offer.version, scanned)
            return show(UpdateState.AllowInstalls(ready))
        }
        store.want(null)
        if (!isStillOffered(ready.offer)) return
        if (!download.has(ready.offer)) {
            fetch(ready)?.let { return fail(ready, it) }
            heldBack(ready)?.let { return show(it) }
            if (!isStillOffered(ready.offer)) return
        }
        faultIn(packages.read(download.file), ready.offer, packages.installed())?.let { return fail(ready, it) }
        // Again, right before Android's question: the page can be left at any time.
        heldBack(ready)?.let { return show(it) }
        show(UpdateState.Handed(ready))
        if (!installer.install(download.file)) show(UpdateState.NotUpdated(ready))
    }

    /** Android asks only on the page and never over a sale: an update closes the app. */
    private suspend fun heldBack(ready: Verdict.Ready): UpdateState? {
        val hasSale = saleIsOpen.first()
        currentCoroutineContext().ensureActive()
        return when {
            !_isOpen.value || !isOnScreen -> UpdateState.Downloaded(ready)
            hasSale -> UpdateState.SaleOpen(ready)
            else -> null
        }
    }

    /** False, with the new verdict on the page, when the server no longer says yes to just this [offer]. */
    private suspend fun isStillOffered(offer: Offer): Boolean {
        val verdict = ask()
        if (verdict is Verdict.Ready && verdict.offer == offer) return true
        download.erase()
        show(UpdateState.Checked(verdict, now()))
        return false
    }

    private suspend fun fetch(ready: Verdict.Ready): Fault? {
        val server = scanned ?: enrolled() ?: return Fault.NoConnection
        show(UpdateState.Downloading(ready, bytes = 0))
        return download.fetch(api(server), ready.offer) { show(UpdateState.Downloading(ready, it)) }
    }

    private fun fail(ready: Verdict.Ready, fault: Fault) {
        download.erase()
        show(UpdateState.Failed(ready, fault))
    }

    private suspend fun ask(server: ServerAddress? = scanned): Verdict {
        val asked = server ?: enrolled()
        val answer = asked?.let { apiCall { api(it).app() } } ?: ApiResult.Unreachable(IOException("No server is known"))
        val verdict = verdict(installed.run { Installed(AppVersion.of(code), certificates) }, answer)
        (answer as? ApiResult.Ok)?.let { ok -> AppVersion.named(ok.value.server.version)?.let { store.heard(it) } }
        // A server that is away or in trouble takes nothing back.
        val isAway = verdict == Verdict.CannotCheck(Why.NoConnection) || answer is ApiResult.Refused && answer.status >= 500
        if (!isAway) store.keep((verdict as? Verdict.Ready)?.offer)
        return verdict
    }

    /** Android closed the app when the person allowed installs: the page is there again and goes on. */
    private suspend fun goOnAfterRestart() {
        tidied.join()
        val kept = store.kept.first()
        val wanted = kept.wanted ?: return
        store.want(null)
        if (!installer.mayInstall() || (kept.wantedAt ?: enrolled()) == null) return
        scanned = kept.wantedAt
        _isOpen.value = true
        start {
            val verdict = ask()
            if (verdict is Verdict.Ready && verdict.offer.version == wanted) install(verdict) else show(UpdateState.Checked(verdict, now()))
        }
    }

    /** At the first start of a new version nothing that was kept is of use, nor is a file without its offer. */
    private suspend fun tidy() {
        val kept = store.kept.first()
        val isUpdated = listOfNotNull(kept.offer?.version, kept.wanted).any { it.code <= installed.code }
        if (isUpdated) store.clear()
        if (isUpdated || kept.offer == null) download.erase()
    }

    private fun isNewer(offer: Offer) = offer.version.code > installed.code

    /** One thing at a time: what was going on ends first. */
    @Synchronized
    private fun start(shows: UpdateState? = UpdateState.Checking, next: suspend () -> Unit) {
        val before = work?.apply { cancel() }
        shows?.let(::show)
        work = scope.launch {
            before?.join()
            tidied.join()
            shows?.let(::show)
            next()
        }
    }

    private fun show(state: UpdateState) {
        _state.value = state
    }

    private companion object {
        val DAY_MS = 24.hours.inWholeMilliseconds
    }
}
