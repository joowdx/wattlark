package app.wattlark.attendant.sale

// Taking add-ons with the single items of a line (024 FR-009 to FR-013). The owner's Counter does the same,
// and both are tested over tests/fixtures/add_ons.json.

/** Of one add-on, with one single item. */
const val MOST_OF_ADD_ON = 99L

/** In one sale; an add-on counts once for each single item that has it. */
const val MOST_ADD_ONS = 200

/** Why a sale cannot take an add-on. */
enum class NoRoom { OnHand, Limit }

/** What the sale can still take of an add-on: so many [units], null for what has none to count, for so many more single items. */
data class AddOnRoom(val units: Long?, val rows: Int)

/** How many of one add-on each single item of a line has. A piece is its number from 1, or null for all of them. */
data class EachHas(val counts: List<Long>) {
    val total: Long get() = counts.sum()

    /** The single items that have it. */
    val rows: Int get() = counts.count { it > 0 }
    private val allHaveIt: Boolean get() = counts.all { it > 0 }

    operator fun get(piece: Int): Long = counts.getOrElse(piece - 1) { 0 }

    fun isOn(piece: Int?): Boolean = if (piece == null) allHaveIt else this[piece] > 0

    /** The number of one single item; for all, how many of them have it. */
    fun have(piece: Int?): Long = if (piece == null) rows.toLong() else this[piece]

    /** For all it goes only to those without it, or off when none is without. What can be more than one goes off with [less]. */
    fun tapped(piece: Int?, oneOnly: Boolean): EachHas = when {
        piece == null -> EachHas(counts.map { if (allHaveIt) 0 else it.coerceAtLeast(1) })
        this[piece] == 0L -> with(piece, 1)
        oneOnly -> with(piece, 0)
        else -> this
    }

    fun more(piece: Int, oneOnly: Boolean): EachHas = with(piece, (this[piece] + 1).coerceAtMost(if (oneOnly) 1 else MOST_OF_ADD_ON))

    fun less(piece: Int): EachHas = with(piece, (this[piece] - 1).coerceAtLeast(0))

    fun onlyOne(): EachHas = EachHas(counts.map { it.coerceAtMost(1) })

    /** The last ones go, or new ones come without it. */
    fun times(items: Int): EachHas = EachHas(List(items) { this[it + 1] })

    /** Those after [piece] move up by one. */
    fun withoutItem(piece: Int): EachHas = EachHas(counts.filterIndexed { at, _ -> at != piece - 1 })

    /** Why [wanted] cannot be in place of this, when the sale has [room] for so much more. Taking off always can. */
    fun noRoomFor(wanted: EachHas, room: AddOnRoom): NoRoom? = when {
        wanted.total > total && room.units != null && wanted.total - total > room.units -> NoRoom.OnHand
        wanted.rows > rows && wanted.rows - rows > room.rows -> NoRoom.Limit
        else -> null
    }

    private fun with(piece: Int, count: Long) = EachHas(counts.mapIndexed { at, had -> if (at == piece - 1) count else had })
}

/** Of an add-on that none of so many single [items] has. */
fun noneOf(items: Int) = EachHas(List(items) { 0 })
