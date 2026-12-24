package app.wattlark.attendant.records

/** A tablet's running clock that a test moves by hand. */
class FakeTablet(override var boot: Int = 1, var elapsed: Long = 1_000) : TabletClock {
    override fun elapsedMs() = elapsed

    fun restart() {
        boot++
        elapsed = 0
    }
}
