package app.wattlark.attendant.ui.signin

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.max
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.ui.components.GRID
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.components.gradient
import app.wattlark.attendant.ui.components.piece
import app.wattlark.attendant.ui.components.pictureGround
import app.wattlark.attendant.ui.theme.ItemPicture
import app.wattlark.attendant.ui.theme.LocalPictureSet
import app.wattlark.attendant.ui.theme.PictureColors

/** The names of the wall and of each of its machines for the tests. */
const val WALL = "picture wall"
const val WALL_MACHINE = "picture wall machine"

private const val COLUMNS = 8
private const val ROWS = 12
private const val SLANT = -12f

/** Between two tiles, of the way from one tile to the next. */
private const val GAP = 0.09f

/** The two machines take four columns and two rows in the middle. */
private const val MACHINE_COLUMN = 2
private const val MACHINE_ROW = 5

private class Place(val column: Int, val row: Int) {
    val isMachines get() = column in MACHINE_COLUMN until COLUMNS - MACHINE_COLUMN && row in MACHINE_ROW until MACHINE_ROW + 2
}

private val places = List(COLUMNS * ROWS) { Place(it % COLUMNS, it / COLUMNS) }.filterNot { it.isMachines }

/** Where the pictures go out, towards the form. */
enum class WallFade {
    Down,
    ToTheRight,
    ;

    internal fun brush(): Brush {
        val stops = arrayOf(0.55f to Color.Black, 0.98f to Color.Transparent)
        return if (this == Down) Brush.verticalGradient(*stops) else Brush.horizontalGradient(*stops)
    }
}

/** The website's slanted wall of pictures (PictureWall.tsx), with a washer and a dryer at work in its middle. */
@Composable
internal fun PictureWall(fade: WallFade, modifier: Modifier = Modifier) {
    val assets = LocalContext.current.assets
    val items = LocalPictureSet.current
    val pictures = remember(items) { wallPictures(assets, items) }
    BoxWithConstraints(contentAlignment = Alignment.Center, modifier = modifier.clipToBounds().testTag(WALL).clearAndSetSemantics {}) {
        // The least with which the slanted wall covers its place, whatever the shape of that.
        val pitch = max(maxWidth * 0.123f + maxHeight * 0.026f, maxHeight * 0.083f + maxWidth * 0.018f)
        val wall = DpSize(pitch * (COLUMNS - GAP), pitch * (ROWS - GAP))
        Box(contentAlignment = Alignment.Center, modifier = Modifier.matchParentSize().fading(fade)) {
            Spacer(Modifier.requiredSize(wall).rotate(SLANT).tiles(pictures))
        }
        Box(Modifier.requiredSize(wall).rotate(SLANT)) {
            Running(ItemKind.Washer, pitch, MACHINE_COLUMN)
            Running(ItemKind.Dryer, pitch, MACHINE_COLUMN + 2)
        }
    }
}

/** A machine at work, upright on its slanted tile so that its water lies level. */
@Composable
private fun Running(kind: ItemKind, pitch: Dp, column: Int) {
    val shape = RoundedCornerShape(12.dp)
    val ground = if (kind == ItemKind.Washer) PictureColors.Washer else PictureColors.Dryer
    Box(
        Modifier
            .offset(pitch * column, pitch * MACHINE_ROW)
            .size(pitch * (2 - GAP))
            .testTag(WALL_MACHINE)
            .shadow(24.dp, shape)
            .clip(shape)
            .gradient(ground),
    ) {
        Picture(ItemPicture(kind), Modifier.rotate(-SLANT), running = true, framed = false)
    }
}

/** All in one drawing: a picture each would be some ninety parts to lay out. */
private fun Modifier.tiles(pictures: List<StillPicture>): Modifier = drawWithCache {
    val pitch = size.width / (COLUMNS - GAP)
    val side = Size(pitch * (1 - GAP), pitch * (1 - GAP))
    val drawings = pictures.map { picture -> pictureGround(picture.colors, side) to picture.pieces.map { it.piece(picture.colors) } }
    onDrawBehind {
        places.forEach { place ->
            // 21 on for each row: a tile's nearest double is as far off as 26 tiles allow.
            val (ground, pieces) = drawings[(place.column + 21 * place.row) % drawings.size]
            translate(place.column * pitch, place.row * pitch) {
                drawRoundRect(ground, size = side, cornerRadius = CornerRadius(8.dp.toPx()))
                scale(side.width / GRID, side.height / GRID, Offset.Zero) { pieces.forEach { it.draw(this) } }
            }
        }
    }
}

/** A layer of its own, which is not drawn again while the machines move. */
private fun Modifier.fading(fade: WallFade): Modifier = graphicsLayer {
    alpha = 0.6f
    compositingStrategy = CompositingStrategy.Offscreen
}.drawWithContent {
    drawContent()
    drawRect(fade.brush(), blendMode = BlendMode.DstIn)
}
