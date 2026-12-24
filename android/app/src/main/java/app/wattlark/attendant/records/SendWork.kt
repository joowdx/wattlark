package app.wattlark.attendant.records

import android.content.Context
import androidx.work.CoroutineWorker
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.AttendantApplication
import java.util.concurrent.TimeUnit

/** Sends what waits while the app is closed (research R9). */
class SendWork(context: Context, parameters: WorkerParameters, private val container: AppContainer) :
    CoroutineWorker(context, parameters) {
    constructor(context: Context, parameters: WorkerParameters) :
        this(context, parameters, (context.applicationContext as AttendantApplication).container)

    override suspend fun doWork(): Result {
        container.sendInBackground()
        return Result.success()
    }

    companion object {
        const val NAME = "send"

        /** Without a network condition, which may want internet that the shop's Wi-Fi does not have. */
        fun schedule(context: Context) {
            val every15Minutes = PeriodicWorkRequestBuilder<SendWork>(15, TimeUnit.MINUTES).build()
            WorkManager.getInstance(context).enqueueUniquePeriodicWork(NAME, ExistingPeriodicWorkPolicy.KEEP, every15Minutes)
        }
    }
}
