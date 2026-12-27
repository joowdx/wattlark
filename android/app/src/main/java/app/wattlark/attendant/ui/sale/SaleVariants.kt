package app.wattlark.attendant.ui.sale

import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.Family
import app.wattlark.attendant.sale.DraftLine
import app.wattlark.attendant.sale.Picked
import app.wattlark.attendant.sale.ValueTile
import app.wattlark.attendant.sale.pickedVariant
import app.wattlark.attendant.sale.priceRange
import app.wattlark.attendant.sale.valueTiles
import app.wattlark.attendant.sale.variantsOf
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update

/** The variants of a family are open, to add one or to change the line with [lineId]. */
data class VariantsOpen(val familyId: String, val picked: Picked, val lineId: Int? = null)

/** A value to tap; [short] when the sale would take more of that variant than there is. */
data class VariantTile(
    val of: ValueTile,
    val isPicked: Boolean,
    val short: Boolean,
    /** Less what the sale sells and uses, as on the cards. */
    val onHand: Long?,
) {
    val canTap: Boolean get() = of.why == null && !short
}

/** What the open sheet shows; [line] is the one that it changes. */
class VariantSheet(
    val family: Family,
    val variants: List<CatalogueItem>,
    val picked: Picked,
    val line: DraftLine?,
    private val shown: (CatalogueItem) -> CatalogueItem,
    private val fits: (CatalogueItem) -> Boolean,
) {
    val prices: LongRange get() = variants.priceRange

    /** The tiles of each option of the family. */
    val options: List<List<VariantTile>>
        get() = valueTiles(family.options, variants, picked).mapIndexed { at, tiles ->
            tiles.map { tile ->
                val variant = if (tile.exact) variantWith(at, tile.value.id) else null
                VariantTile(tile, isPicked = picked[at] == tile.value.id, short = tile.why == null && variant?.let(fits) == false, onHand = variant?.let(shown)?.onHand)
            }
        }
    val pickedVariant: CatalogueItem? get() = variants.pickedVariant(picked)

    /** A line with more than one option changes with Done, so that each of them can be changed first. */
    val waitsForDone: Boolean get() = line != null && family.options.size > 1

    internal fun canTap(at: Int, valueId: String) = options.getOrNull(at)?.any { it.of.value.id == valueId && it.canTap } == true

    /** With this value; without it when it was picked, for a value that does not go with it. */
    internal fun tapping(at: Int, valueId: String): Picked = with(at, valueId.takeUnless { family.options.size > 1 && it == picked[at] })

    private fun with(at: Int, valueId: String?): Picked = family.options.indices.map { if (it == at) valueId else picked[it] }

    private fun variantWith(at: Int, valueId: String) = variants.pickedVariant(with(at, valueId))
}

/** Null once the family, or the line that it was opened for, is gone. */
val SaleScreenState.variantSheet: VariantSheet?
    get() {
        val open = variantsOpen ?: return null
        val family = catalogue?.families?.firstOrNull { it.id == open.familyId } ?: return null
        val line = open.lineId?.let { id -> lines.firstOrNull { it.id == id } ?: return null }
        val variants = catalogue.variantsOf(family).ifEmpty { return null }
        val picked = family.options.indices.map(open.picked::getOrNull)
        return VariantSheet(family, variants, picked, line, ::shown) { if (line == null) oneOf(it) != null else canBecome(line, it) }
    }

/** Which variant of an item is sold, in the sale on screen (025 US2). */
class SaleVariants(private val sale: MutableStateFlow<SaleScreenState>) {
    fun open(familyId: String) = sale.update { if (it.busy) it else it.copy(variantsOpen = VariantsOpen(familyId, picked = emptyList())) }

    /** Another variant for [line], from what it has now. */
    fun change(line: DraftLine) = sale.update {
        val familyId = line.familyId
        if (it.busy || familyId == null) it else it.copy(variantsOpen = VariantsOpen(familyId, line.picked, line.id))
    }

    fun close() = sale.update { it.copy(variantsOpen = null) }

    /** A value of the option at this place. The last one that was missing decides. */
    fun pick(at: Int, valueId: String) = sale.update { state ->
        val sheet = state.variantSheet
        if (state.busy || sheet?.canTap(at, valueId) != true) return@update state
        val now = state.copy(variantsOpen = state.variantsOpen?.copy(picked = sheet.tapping(at, valueId)))
        if (sheet.waitsForDone) now else now.decided()
    }

    fun done() = sale.update { if (it.busy) it else it.decided() }

    /** With a full pick the sheet closes, and the line is changed or one is added. */
    private fun SaleScreenState.decided(): SaleScreenState {
        val sheet = variantSheet ?: return this
        val variant = sheet.pickedVariant ?: return this
        val closed = copy(variantsOpen = null)
        return if (sheet.line == null) closed.tapped(variant) else closed.changingTo(variant, sheet.line)
    }
}

private fun SaleScreenState.changingTo(variant: CatalogueItem, line: DraftLine): SaleScreenState {
    val prices = catalogue ?: return this
    val same = variant.id == line.item.id && line.stop == null
    return if (same || !canBecome(line, variant)) this else changing(line) { ofVariant(variant, prices) }
}
