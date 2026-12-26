package app.wattlark.attendant.ui.sale

import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import app.wattlark.attendant.R
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.sale.DraftPart
import app.wattlark.attendant.ui.components.AppSheet
import app.wattlark.attendant.ui.components.PickTiles
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.SheetHead
import app.wattlark.attendant.ui.components.Tile
import app.wattlark.attendant.ui.components.TileMark
import app.wattlark.attendant.ui.theme.picture

/** What one choice offers. A tap picks and closes; the price of [inPackage] stays, so the tiles have none. */
@Composable
fun ChoiceTiles(choice: DraftPart, inPackage: CatalogueItem, ownUnits: Boolean, canPick: (String) -> Boolean, onPick: (String) -> Unit, onDismiss: () -> Unit) = AppSheet(onDismiss) {
    SheetHead(choice.name, stringResource(R.string.pick_same_price, inPackage.name)) { Picture(inPackage.picture, it) }
    PickTiles(
        choice.options.map { option ->
            Tile(
                option,
                onTap = { onPick(option.id) },
                mark = if (option == choice.item) TileMark.Picked else TileMark.Free,
                reason = if (canPick(option.id)) null else tooFewText(option.onHand ?: 0),
                role = Role.RadioButton,
                name = choice.nameOf(option),
            )
        },
        ownUnits,
        Modifier.verticalScroll(rememberScrollState()).selectableGroup().padding(horizontal = ScreenMargin),
    )
}

/** Why no more of something can be taken. */
@Composable
internal fun tooFewText(onHand: Long): String =
    if (onHand > 0) stringResource(R.string.tile_only_on_hand, onHand) else stringResource(R.string.pick_none_on_hand)
