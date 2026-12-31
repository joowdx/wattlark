package app.wattlark.attendant.update

import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.Settings
import androidx.core.content.FileProvider
import java.io.File

/** Android asks the person and installs; what they answer it does not tell (031 R8). */
interface Installer {
    fun mayInstall(): Boolean

    /** Where the person allows it. Android may close the app when they do. */
    fun openSetting()

    /** False when nothing opened. */
    fun install(file: File): Boolean
}

class AndroidInstaller(context: Context) : Installer {
    private val app = context.applicationContext

    override fun mayInstall() = app.packageManager.canRequestPackageInstalls()

    override fun openSetting() {
        open(Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.fromParts("package", app.packageName, null)))
    }

    /** Android's own screen ends with Open; an installer session would close the app and show nothing. */
    override fun install(file: File) = open(
        Intent(Intent.ACTION_VIEW)
            .setDataAndType(FileProvider.getUriForFile(app, "${app.packageName}.update", file), "application/vnd.android.package-archive")
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION),
    )

    private fun open(intent: Intent) = try {
        app.startActivity(intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        true
    } catch (_: ActivityNotFoundException) {
        false
    }
}
