package app.wattlark.attendant

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.test.setMain
import org.junit.rules.ExternalResource

/**
 * The main thread of a test, the same one for all of them. A screen's last request may come back after its test
 * ended: that must find a main thread, and not one that is being replaced for the next test at that moment.
 *
 * It has no test clock, which would be shared too: a wait on it takes its real time.
 */
class MainRule : ExternalResource() {
    override fun before() = set

    private companion object {
        @OptIn(ExperimentalCoroutinesApi::class)
        val set by lazy { Dispatchers.setMain(Dispatchers.Unconfined) }
    }
}

/** For what follows a screen's state a moment later, on another thread. The test's own time limit ends the wait. */
suspend fun waitUntil(done: suspend () -> Boolean) {
    while (!done()) {
        currentCoroutineContext().ensureActive()
        Thread.sleep(20)
    }
}
