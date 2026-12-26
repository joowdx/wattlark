package app.wattlark.attendant.sale

import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.FamilyOption
import app.wattlark.attendant.api.Ref

// What can be picked of an item with variants, option by option (025 R9). The owner's Counter decides the same,
// and both are tested over tests/fixtures/variants.json.

/** The id of the picked value of each option; null where nothing is picked yet. */
typealias Picked = List<String?>

/** Why a value cannot be tapped. */
sealed interface WhyNot {
    data object NotSold : WhyNot

    /** The names of the picked [values] that it is not sold with. */
    data class NotWith(val values: List<String>) : WhyNot

    data object NoneOnHand : WhyNot
}

/** One value to tap. */
data class ValueTile(
    val value: Ref,
    /** The lowest it can cost with what is picked; null when no variant has it. */
    val priceMinor: Long?,
    /** The other options are picked, so the price and the units are those of one variant. */
    val exact: Boolean,
    val onHand: Long?,
    val why: WhyNot?,
)

/** The variant that has all the picked values; none while one is missing. */
fun List<CatalogueItem>.pickedVariant(picked: Picked): CatalogueItem? =
    firstOrNull { variant -> variant.values.withIndex().all { (at, id) -> id == picked.getOrNull(at) } }

/** The tiles of each option, in the owner's order. */
fun valueTiles(options: List<FamilyOption>, variants: List<CatalogueItem>, picked: Picked): List<List<ValueTile>> =
    options.mapIndexed { at, option ->
        val others = options.pickedBeside(at, picked)
        option.values.map { value ->
            tileOf(value, variants.filter { it.values.getOrNull(at) == value.id }, others, complete = others.size == options.size - 1)
        }
    }

private data class PickedValue(val at: Int, val value: Ref)

private fun List<FamilyOption>.pickedBeside(at: Int, picked: Picked): List<PickedValue> = mapIndexedNotNull { other, option ->
    option.values.firstOrNull { it.id == picked.getOrNull(other) }?.takeIf { other != at }?.let { PickedValue(other, it) }
}

/** The tile of [value], which [having] are the variants of. */
private fun tileOf(value: Ref, having: List<CatalogueItem>, others: List<PickedValue>, complete: Boolean): ValueTile {
    val left = having.filter { variant -> others.all { variant.goesWith(it) } }
    if (left.isEmpty()) {
        val why = if (having.isEmpty()) WhyNot.NotSold else WhyNot.NotWith(having.inTheWay(others))
        return ValueTile(value, priceMinor = null, exact = false, onHand = null, why)
    }
    return ValueTile(
        value,
        priceMinor = left.minOf { it.priceMinor },
        exact = complete,
        onHand = if (complete) left.first().onHand else null,
        why = WhyNot.NoneOnHand.takeIf { left.all { variant -> variant.onHand?.let { it <= 0 } == true } },
    )
}

private fun CatalogueItem.goesWith(other: PickedValue) = values.getOrNull(other.at) == other.value.id

/** The picked values that none of these has; all of them when only together they are too much. */
private fun List<CatalogueItem>.inTheWay(others: List<PickedValue>): List<String> {
    val alone = others.filter { other -> none { it.goesWith(other) } }
    return alone.ifEmpty { others }.map { it.value.name }
}
