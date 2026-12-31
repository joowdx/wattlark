package app.wattlark.attendant

import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.CountDownLatch
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.concurrent.thread
import kotlin.coroutines.EmptyCoroutineContext
import kotlinx.coroutines.Dispatchers
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.Description
import org.junit.runners.model.Statement

/** Tests failed now and then, when a screen of the test before was still at work. */
class MainRuleTest {
    @Test
    fun what_a_test_left_running_does_not_clash_with_the_next_one() {
        val problems = CopyOnWriteArrayList<Throwable>()
        val going = AtomicBoolean(true)
        val started = CountDownLatch(2)
        MainRule().runEmpty()
        val leftRunning = List(2) {
            thread {
                while (going.get()) {
                    runCatching { Dispatchers.Main.isDispatchNeeded(EmptyCoroutineContext) }.onFailure(problems::add)
                    started.countDown()
                }
            }
        }
        started.await()

        repeat(20_000) { if (problems.isEmpty()) runCatching { MainRule().runEmpty() }.onFailure(problems::add) }
        going.set(false)
        leftRunning.forEach(Thread::join)

        assertEquals(emptyList<String>(), problems.map { it.toString() }.distinct())
    }

    private fun MainRule.runEmpty() = apply(object : Statement() { override fun evaluate() = Unit }, Description.EMPTY).evaluate()
}
