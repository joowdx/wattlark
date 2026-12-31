package app.wattlark.attendant.update

import java.io.File
import java.util.concurrent.CopyOnWriteArrayList

/** Stands in for Android, which only a person can answer. */
class FakeInstaller : Installer {
    @Volatile var may = true
    @Volatile var works = true
    @Volatile var settings = 0
    val handed = CopyOnWriteArrayList<File>()

    override fun mayInstall() = may

    override fun openSetting() {
        settings++
    }

    override fun install(file: File): Boolean {
        handed += file
        return works
    }
}

/** Version 0.4.0 is installed, and every file is a good 0.4.1. */
class FakePackages : Packages {
    @Volatile var installed = ReadPackage("app.wattlark.attendant", 400, setOf("a".repeat(64)))
    @Volatile var read: ReadPackage? = installed.copy(code = 401)

    /** What happens on the device while Android reads the file. */
    @Volatile var whileReading: () -> Unit = {}

    override fun installed() = installed

    override fun read(file: File): ReadPackage? {
        whileReading()
        return read
    }
}
