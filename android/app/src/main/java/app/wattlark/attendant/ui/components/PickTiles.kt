package app.wattlark.attendant.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

private val Across = 14.dp

/** [tiles] in rows of equal squares, as many as fit but three at the least; large text gets two. */
@Composable
fun PickTiles(tiles: List<Tile>, ownUnits: Boolean, modifier: Modifier = Modifier) {
    val large = largeFont()
    BoxWithConstraints(modifier = modifier.fillMaxWidth().padding(vertical = RingRoom)) {
        val columns = columnsIn(maxWidth, large)
        TileRows(tiles, columns, down = 20.dp) { tile, each -> PickTile(tile, ownUnits, each) }
    }
}

/** Equal widths; a last row that is not full keeps them. */
@Composable
internal fun <T> TileRows(tiles: List<T>, columns: Int, down: Dp, row: Modifier = Modifier, tile: @Composable (T, Modifier) -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(down)) {
        tiles.chunked(columns).forEach { inRow ->
            Row(horizontalArrangement = Arrangement.spacedBy(Across), modifier = row) {
                inRow.forEach { tile(it, Modifier.weight(1f)) }
                repeat(columns - inRow.size) { Spacer(Modifier.weight(1f)) }
            }
        }
    }
}

private fun columnsIn(width: Dp, large: Boolean): Int {
    val smallest = if (large) 150.dp else 104.dp
    return ((width + Across) / (smallest + Across)).toInt().coerceAtLeast(if (large) 2 else 3)
}
