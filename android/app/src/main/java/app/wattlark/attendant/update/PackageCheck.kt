package app.wattlark.attendant.update

import android.content.Context
import android.content.pm.PackageInfo
import android.content.pm.PackageManager
import android.content.pm.Signature
import android.os.Build
import java.io.File
import java.security.MessageDigest

/** What Android says of an app, installed or in a file. */
data class ReadPackage(val name: String, val code: Int, val certificates: Set<String>)

interface Packages {
    fun installed(): ReadPackage

    /** Null when [file] is not an app. */
    fun read(file: File): ReadPackage?
}

/** Null when [read] may take the place of [installed] (031 R7). */
fun faultIn(read: ReadPackage?, offer: Offer, installed: ReadPackage): Fault? = when {
    read == null -> Fault.Damaged
    read.name != installed.name -> Fault.NotWattlark
    installed.certificates.isEmpty() || read.certificates != installed.certificates -> Fault.OtherKey
    read.code <= installed.code -> Fault.NotNewer
    // The server supports the version on offer, and said nothing about another one.
    read.code != offer.version.code -> Fault.Damaged
    else -> null
}

class AndroidPackages(context: Context) : Packages {
    private val app = context.applicationContext

    override fun installed(): ReadPackage = read(app.packageManager.getPackageInfo(app.packageName, SIGNERS))

    override fun read(file: File): ReadPackage? = app.packageManager.getPackageArchiveInfo(file.path, SIGNERS)?.let(::read)

    private fun read(info: PackageInfo) = ReadPackage(
        info.packageName,
        // No version of ours goes past what fits.
        if (Build.VERSION.SDK_INT >= 28) info.longVersionCode.toInt() else @Suppress("DEPRECATION") info.versionCode,
        info.signers().map { it.sha256() }.toSet(),
    )

    /** Of a file, Android 9, 10 and early 13 fill only the old form. */
    @Suppress("DEPRECATION")
    private fun PackageInfo.signers(): List<Signature> {
        val now = if (Build.VERSION.SDK_INT >= 28) signingInfo?.apkContentsSigners else null
        return (now ?: signatures).orEmpty().toList()
    }

    private fun Signature.sha256() =
        MessageDigest.getInstance("SHA-256").digest(toByteArray()).joinToString("") { "%02x".format(it) }

    private companion object {
        @Suppress("DEPRECATION")
        val SIGNERS = PackageManager.GET_SIGNATURES or if (Build.VERSION.SDK_INT >= 28) PackageManager.GET_SIGNING_CERTIFICATES else 0
    }
}
