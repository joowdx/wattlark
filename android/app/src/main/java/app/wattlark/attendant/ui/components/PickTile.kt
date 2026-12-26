package app.wattlark.attendant.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.indication
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.PillShape
import app.wattlark.attendant.ui.theme.picture

/** One thing that can be picked: a service or product of a choice, or an add-on. */
class Tile(
    val item: CatalogueItem,
    val onTap: () -> Unit,
    val mark: TileMark = TileMark.Free,
    /** Null when picking it changes no amount. */
    val price: String? = null,
    /** Why it cannot be picked now, in place of its units. */
    val reason: String? = null,
    /** What is said of it in place of its units, while it can still be picked. */
    val note: String? = null,
    /** False when a tap would change nothing, which is no fault of it. */
    val canTap: Boolean = true,
    val steps: TileSteps? = null,
    val role: Role = Role.Button,
    /** Of a variant among others of its item, only its values. */
    val name: String = item.name,
)

/** What is in the corner of its picture. */
sealed interface TileMark {
    data object Free : TileMark

    data object Picked : TileMark

    /** From before, so that it cannot be taken off here. */
    data object Had : TileMark

    data class Taken(val count: Long) : TileMark

    /** Of several that are picked for at once, only some have it. */
    data class Some(val have: Int, val of: Int) : TileMark
}

/** − and + at the foot of the picture, for what can be taken more than once. */
class TileSteps(val onLess: () -> Unit, val onMore: () -> Unit, val canAdd: Boolean)

/** All of it is the button, and it reads as one item: "Water Repellent, ₱ 60.00, 34 on hand, sachet", then "2 taken". */
@Composable
fun PickTile(tile: Tile, ownUnits: Boolean, modifier: Modifier = Modifier) {
    val item = tile.item
    val offered = tile.reason == null
    val interactions = remember { MutableInteractionSource() }
    val units = tile.note ?: item.onHand?.let { spokenStock(it, item.unit.orEmpty(), item.low, item.belowZero, ownUnits) }
    val spoken = (if (offered) listOfNotNull(tile.name, tile.price, units) else listOf(tile.name, tile.reason)).joinToString(", ")
    val state = tile.mark.spoken()
    Column(
        modifier = modifier
            .clickable(interactions, indication = null, enabled = offered && tile.canTap, role = tile.role, onClick = tile.onTap)
            .semantics {
                contentDescription = spoken
                state?.let { stateDescription = it }
                if (tile.role == Role.RadioButton) selected = tile.mark == TileMark.Picked
            },
    ) {
        Box(modifier = tile.mark.ringColor?.let { Modifier.ring(it) } ?: Modifier) {
            Picture(item.picture, Modifier.fillMaxWidth().clip(TileShape).dimmedUnless(offered).indication(interactions, ripple()))
            Mark(tile.mark, Modifier.align(Alignment.TopEnd).padding(8.dp))
            tile.steps?.let { Steps(it, tile.name, Modifier.align(Alignment.BottomCenter)) }
        }
        Column(modifier = Modifier.padding(top = 10.dp).clearAndSetSemantics {}) {
            Text(tile.name, style = MaterialTheme.typography.titleSmall, color = if (offered) AppColors.Text else AppColors.SecondaryText)
            tile.price?.let { Fact(it) }
            when {
                tile.reason != null -> Fact(tile.reason, AppColors.Warning)
                tile.note != null -> Fact(tile.note)
                item.onHand != null -> Fact(unitsOf(stringResource(R.string.tile_on_hand, item.onHand), ownUnits))
            }
        }
    }
}

@Composable
internal fun Fact(text: String, color: Color = AppColors.SecondaryText) = Text(text, style = MaterialTheme.typography.bodySmall, color = color)

private val TileMark.ringColor: Color?
    @Composable get() = when (this) {
        TileMark.Picked, is TileMark.Taken -> MaterialTheme.colorScheme.primary
        TileMark.Had -> AppColors.InactiveTab
        TileMark.Free, is TileMark.Some -> null
    }

@Composable
private fun TileMark.spoken(): String? = when (this) {
    TileMark.Free, TileMark.Had -> null
    TileMark.Picked -> stringResource(R.string.tile_picked)
    is TileMark.Taken -> stringResource(R.string.tile_taken, count)
    is TileMark.Some -> stringResource(R.string.tile_some, have, of)
}

@Composable
internal fun Mark(mark: TileMark, modifier: Modifier) {
    val colors = MaterialTheme.colorScheme
    when (mark) {
        TileMark.Free -> Unit
        TileMark.Picked -> Disc(colors.primary, modifier) { Tick(colors.onPrimary) }
        TileMark.Had -> Disc(AppColors.SecondaryOnColor, modifier) { Tick(AppColors.Background) }
        is TileMark.Taken -> Disc(colors.primary, modifier) { Text("${mark.count}", style = MaterialTheme.typography.titleSmall, color = colors.onPrimary) }
        is TileMark.Some -> Disc(AppColors.Background, modifier) { Text(stringResource(R.string.tile_some, mark.have, mark.of), style = MaterialTheme.typography.titleSmall, color = colors.primary) }
    }
}

@Composable
private fun Tick(color: Color) = Icon(painterResource(R.drawable.ic_tick), contentDescription = null, tint = color, modifier = Modifier.size(20.dp))

@Composable
private fun Disc(color: Color, modifier: Modifier, content: @Composable () -> Unit) {
    Box(
        contentAlignment = Alignment.Center,
        modifier = modifier.defaultMinSize(32.dp, 32.dp).background(color, PillShape).padding(horizontal = 6.dp).clearAndSetSemantics {},
    ) { content() }
}

/** In the picture, so that nothing moves when it is taken. */
@Composable
private fun Steps(steps: TileSteps, name: String, modifier: Modifier) {
    Row(
        horizontalArrangement = Arrangement.SpaceBetween,
        modifier = modifier.fillMaxWidth().background(AppColors.Background.copy(alpha = 0.85f), RoundedCornerShape(bottomStart = 8.dp, bottomEnd = 8.dp)),
    ) {
        RoundButton(R.drawable.ic_less, stringResource(R.string.sale_quantity_less, name), steps.onLess, drawn = 48.dp, filled = false)
        RoundButton(R.drawable.ic_more, stringResource(R.string.sale_quantity_more, name), steps.onMore, Modifier.dimmedUnless(steps.canAdd), drawn = 48.dp, filled = false, enabled = steps.canAdd)
    }
}

private val TileShape = RoundedCornerShape(8.dp)
private val RingGap = 3.dp
private val RingWidth = 3.dp

/** How far the ring is outside the picture: a list of tiles leaves so much room. */
internal val RingRoom = RingGap + RingWidth

private fun Modifier.ring(color: Color) = drawBehind {
    val out = (RingGap + RingWidth / 2).toPx()
    drawRoundRect(
        color,
        topLeft = Offset(-out, -out),
        size = Size(size.width + 2 * out, size.height + 2 * out),
        cornerRadius = CornerRadius(8.dp.toPx() + out),
        style = Stroke(RingWidth.toPx()),
    )
}
