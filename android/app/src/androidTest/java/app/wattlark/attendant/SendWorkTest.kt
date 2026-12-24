package app.wattlark.attendant

import android.content.Context
import androidx.test.core.app.ApplicationProvider
import androidx.work.ListenableWorker
import androidx.work.NetworkType
import androidx.work.WorkInfo
import androidx.work.WorkManager
import androidx.work.WorkerFactory
import androidx.work.WorkerParameters
import androidx.work.testing.TestListenableWorkerBuilder
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.StockEntryLine
import app.wattlark.attendant.api.StockEntryType
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.RecordState
import app.wattlark.attendant.records.SendWork
import app.wattlark.attendant.records.Seller
import app.wattlark.attendant.records.SystemTabletClock
import app.wattlark.attendant.records.madeBy
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class SendWorkTest {
    private val context = ApplicationProvider.getApplicationContext<Context>()
    private val shop = TestShop(context)

    @After
    fun close() = shop.close()

    @Test
    fun f013_as3_6_the_job_sends_with_nobody_signed_in_and_no_screen_open() = runBlocking {
        shop.answer("POST records/stock", TestShop.STOCKED)
        repeat(3) { shop.records.add(shop.records.enrolments().last(), stockIn(), RecordState.Waiting) }
        shop.signOut()

        assertEquals(ListenableWorker.Result.success(), job().doWork())

        assertEquals(3, shop.count("POST records/stock"))
        assertTrue(shop.records.records.first().isEmpty())
    }

    @Test
    fun f013_as3_6_the_job_keeps_the_records_when_there_is_no_server() = runBlocking {
        shop.records.add(shop.records.enrolments().last(), stockIn(), RecordState.Waiting)
        shop.server.close()

        assertEquals(ListenableWorker.Result.success(), job().doWork())

        assertEquals(1, shop.records.records.first().size)
    }

    /** WorkManager may hold back a job that needs a network when the Wi-Fi has no internet (research R9). */
    @Test
    fun f013_as3_6_the_job_runs_every_15_minutes_whatever_the_network() {
        val job = WorkManager.getInstance(context).getWorkInfosForUniqueWork(SendWork.NAME).get().single()

        assertTrue("${job.state}", job.state in listOf(WorkInfo.State.ENQUEUED, WorkInfo.State.RUNNING))
        assertEquals(TimeUnit.MINUTES.toMillis(15), job.periodicityInfo!!.repeatIntervalMillis)
        assertEquals(NetworkType.NOT_REQUIRED, job.constraints.requiredNetworkType)
    }

    private fun job(): SendWork = TestListenableWorkerBuilder<SendWork>(context).setWorkerFactory(object : WorkerFactory() {
        override fun createWorker(appContext: Context, workerClassName: String, workerParameters: WorkerParameters) =
            SendWork(appContext, workerParameters, shop.container)
    }).build()

    private fun stockIn() = Entry.StockMoved(StockEntryType.StockIn, listOf(StockEntryLine("soap", 2)))
        .madeBy(Seller("sign-in-1", Ref("u1", "Ana")), SystemTabletClock(context))
}
