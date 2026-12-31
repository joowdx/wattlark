package app.wattlark.attendant.update

import kotlinx.serialization.Serializable

/** A version of the app or the server (031 data-model "Version"): people read the [name], the [code] tells which is newer. */
@Serializable
data class AppVersion(val name: String, val code: Int) : Comparable<AppVersion> {
    override fun compareTo(other: AppVersion) = code.compareTo(other.code)

    companion object {
        /** Codes below this are of apps from before the shared number. They have no other name. */
        private const val FIRST = 100
        private val WRITTEN = Regex("""(0|[1-9]\d{0,4})\.(0|[1-9]\d?)\.(0|[1-9]\d?)""")

        /** Null when [name] is not a version. */
        fun named(name: String): AppVersion? {
            val (major, minor, patch) = WRITTEN.matchEntire(name)?.destructured ?: return null
            val code = major.toInt() * 10_000 + minor.toInt() * 100 + patch.toInt()
            return if (code < FIRST) null else AppVersion(name, code)
        }

        fun of(code: Int): AppVersion =
            AppVersion(if (code < FIRST) code.toString() else "${code / 10_000}.${code / 100 % 100}.${code % 100}", code)
    }
}
