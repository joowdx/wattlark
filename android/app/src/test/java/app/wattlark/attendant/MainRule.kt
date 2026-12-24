package app.wattlark.attendant

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.setMain
import org.junit.rules.ExternalResource

/**
 * The main thread of a test. There is still one when the test ends: a screen's last request may come
 * back after that, and without a main thread its error would fail whichever test runs next.
 */
@OptIn(ExperimentalCoroutinesApi::class)
class MainRule : ExternalResource() {
    override fun before() = Dispatchers.setMain(UnconfinedTestDispatcher())

    /** Not a test's own, whose clock the next test would take over. */
    override fun after() = Dispatchers.setMain(Dispatchers.Unconfined)
}
