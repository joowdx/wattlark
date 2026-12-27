package app.wattlark.attendant.ui.sale

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.sale.AddOnRoom
import app.wattlark.attendant.sale.DraftLine
import app.wattlark.attendant.sale.EachHas
import app.wattlark.attendant.sale.MOST_ADD_ONS
import app.wattlark.attendant.sale.NoRoom
import app.wattlark.attendant.sale.RefusedAddOn
import app.wattlark.attendant.sale.noneOf
import app.wattlark.attendant.ui.components.AppSheet
import app.wattlark.attendant.ui.components.ChoiceChip
import app.wattlark.attendant.ui.components.PickTiles
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.SheetHead
import app.wattlark.attendant.ui.components.Tile
import app.wattlark.attendant.ui.components.TileMark
import app.wattlark.attendant.ui.components.TileSteps
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.theme.picture

class AddOnActions(
    /** Another single item, or all with null. */
    val onWho: (Int?) -> Unit,
    val onTap: (String) -> Unit,
    val onMore: (String) -> Unit,
    val onLess: (String) -> Unit,
    val onDone: () -> Unit,
)

/** What [line] offers on top, for its single item [piece] or for all with null. It stays open until Done. */
@Composable
fun AddOnTiles(line: DraftLine, piece: Int?, currency: String, ownUnits: Boolean, roomFor: (CatalogueItem) -> AddOnRoom, actions: AddOnActions) = AppSheet(actions.onDone) {
    val items = line.quantity.toInt()
    SheetHead(stringResource(R.string.add_ons), line.item.name) { Picture(line.item.picture, it) }
    if (items > 1) ForWhich(line.item.name, (1..items).toList(), piece, actions.onWho)
    PickTiles(
        line.addOns.offered.map { tileOf(it, line.addOns.of(it.id) ?: noneOf(items), piece, currency, roomFor(it), actions) } +
            line.addOns.refused.map { refusedTile(it) },
        ownUnits,
        Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState()).padding(horizontal = ScreenMargin, vertical = 8.dp),
    )
    TilesFoot(
        if (items > 1) stringResource(R.string.add_ons_for_all, items) else stringResource(R.string.add_ons),
        formatMoney(line.addOns.totalMinor, currency),
        stringResource(R.string.add_ons_done),
        actions.onDone,
    )
}

@Composable
internal fun refusedTile(addOn: RefusedAddOn) =
    Tile(addOn.item, onTap = {}, reason = stringResource(R.string.not_with, addOn.values.joinToString(", ")))

@Composable
private fun tileOf(item: CatalogueItem, each: EachHas, piece: Int?, currency: String, room: AddOnRoom, actions: AddOnActions): Tile {
    val isOn = each.isOn(piece)
    return Tile(
        item,
        onTap = { actions.onTap(item.id) },
        mark = when {
            isOn && (piece == null || item.oneOnly) -> TileMark.Picked
            isOn -> TileMark.Taken(each.have(piece))
            piece == null && each.rows > 0 -> TileMark.Some(each.rows, each.counts.size)
            else -> TileMark.Free
        },
        price = formatMoney(item.priceMinor, currency),
        reason = each.noRoomFor(each.tapped(piece, item.oneOnly), room)?.let { reasonText(it, item) },
        steps = if (piece == null || !isOn || item.oneOnly) null else stepsOf(item, each, piece, room, actions),
    )
}

private fun stepsOf(item: CatalogueItem, each: EachHas, piece: Int, room: AddOnRoom, actions: AddOnActions): TileSteps {
    val more = each.more(piece, item.oneOnly)
    return TileSteps(onLess = { actions.onLess(item.id) }, onMore = { actions.onMore(item.id) }, canAdd = more != each && each.noRoomFor(more, room) == null)
}

@Composable
internal fun reasonText(noRoom: NoRoom, item: CatalogueItem): String = when (noRoom) {
    NoRoom.OnHand -> tooFewText(item.onHand ?: 0)
    NoRoom.Limit -> stringResource(R.string.add_ons_limit, MOST_ADD_ONS)
}

/** The single items by their [numbers]; [piece] is the place of the chosen one in them. Opened there, with the one before it in sight. */
@Composable
internal fun ForWhich(name: String, numbers: List<Int>, piece: Int?, onWho: (Int?) -> Unit) {
    val spoken = stringResource(R.string.add_ons_for_which)
    LazyRow(
        state = rememberLazyListState(initialFirstVisibleItemIndex = ((piece ?: 0) - 1).coerceAtLeast(0)),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        contentPadding = PaddingValues(horizontal = ScreenMargin),
        modifier = Modifier.fillMaxWidth().padding(bottom = 4.dp).selectableGroup().semantics { contentDescription = spoken },
    ) {
        item { ChoiceChip(stringResource(R.string.add_ons_all, numbers.size), piece == null, onSelect = { onWho(null) }) }
        itemsIndexed(numbers) { at, number ->
            ChoiceChip("$number", piece == at + 1, onSelect = { onWho(at + 1) }, Modifier.semantics { contentDescription = "$name $number" })
        }
    }
}
