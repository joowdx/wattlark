package app.wattlark.attendant.ui.components

import androidx.compose.animation.core.InfiniteTransition
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.shape.GenericShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.testTag
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.ui.theme.ItemPicture
import app.wattlark.attendant.ui.theme.LocalMotionAllowed
import app.wattlark.attendant.ui.theme.LocalPictureSet
import app.wattlark.attendant.ui.theme.PictureColors
import app.wattlark.attendant.ui.theme.PictureShape

const val MOVING_TAG = "picture-moving"

fun pictureMoves(running: Boolean, motionAllowed: Boolean) = running && motionAllowed

/**
 * The drawing of an item or machine. It has no meaning for screen readers: the text beside it names
 * the item. [framed] adds the coloured square; without it only the object is drawn. A [frameRatio] over 1
 * makes the frame wider than the object, which stays in the middle.
 */
@Composable
fun Picture(
    picture: ItemPicture,
    modifier: Modifier = Modifier,
    running: Boolean = false,
    framed: Boolean = true,
    frameRatio: Float = 1f,
) {
    val kind = picture.kind
    val set = LocalPictureSet.current
    val colors = set.colors(picture)
    val moves = pictureMoves(running, LocalMotionAllowed.current) && kind in setOf(ItemKind.Washer, ItemKind.Dryer)
    val frame = if (framed) Modifier.clip(PictureShape).gradient(colors) else Modifier
    Box(contentAlignment = Alignment.Center, modifier = modifier.aspectRatio(frameRatio).then(frame)) {
        if (!moves) {
            Spacer(Modifier.fillMaxHeight().aspectRatio(1f).pieces { set.drawing(picture)?.map { it.piece(colors) } ?: stillMachine(kind, colors) })
            return@Box
        }
        Spacer(Modifier.fillMaxSize().pieces { door(colors) })
        Box(modifier = Modifier.fillMaxSize().clip(DoorShape).testTag(MOVING_TAG)) {
            val motion = rememberInfiniteTransition(label = "running")
            if (kind == ItemKind.Washer) MovingWater(motion, colors) else RisingHeat(motion, colors)
        }
        Spacer(Modifier.fillMaxSize().pieces { if (kind == ItemKind.Washer) bubbles() + shine() else shine() })
    }
}

/** The values are read only in graphicsLayer, so a frame moves finished layers and redraws nothing. */
@Composable
private fun MovingWater(motion: InfiniteTransition, colors: PictureColors) {
    val tilt = motion.animateFloat(
        initialValue = -13f,
        targetValue = 13f,
        animationSpec = infiniteRepeatable(tween(1_300), RepeatMode.Reverse),
        label = "tilt",
    )
    val back = motion.loop(1_800)
    val front = motion.loop(1_300)
    Box(modifier = Modifier.fillMaxSize().graphicsLayer { rotationZ = tilt.value }) {
        Spacer(
            Modifier
                .fillMaxSize()
                .graphicsLayer { translationX = back.value * size.width * WAVE_LENGTH / GRID }
                .pieces { listOf(backWave(colors)) },
        )
        Spacer(
            Modifier
                .fillMaxSize()
                .graphicsLayer { translationX = -front.value * size.width * WAVE_LENGTH / GRID }
                .pieces { listOf(frontWave()) },
        )
    }
}

@Composable
private fun RisingHeat(motion: InfiniteTransition, colors: PictureColors) {
    listOf(1_700, 1_350, 2_000).forEachIndexed { line, duration ->
        val rise = motion.loop(duration)
        Spacer(
            Modifier
                .fillMaxSize()
                .graphicsLayer { translationY = -rise.value * size.height * HEAT_LENGTH / GRID }
                .pieces { listOf(heat(line, colors, copies = 2)) },
        )
    }
}

@Composable
private fun InfiniteTransition.loop(durationMs: Int): State<Float> =
    animateFloat(0f, 1f, infiniteRepeatable(tween(durationMs, easing = LinearEasing)), label = "loop")

private fun Modifier.pieces(build: () -> List<Piece>): Modifier = drawWithCache {
    val pieces = build()
    onDrawBehind { drawPieces(pieces) }
}

internal fun Modifier.gradient(colors: PictureColors): Modifier = drawWithCache {
    val brush = pictureGround(colors, size)
    onDrawBehind { drawRect(brush) }
}

/** From the top left, as far as the opposite corner. */
internal fun pictureGround(colors: PictureColors, size: Size) = Brush.radialGradient(
    listOf(colors.light, colors.dark),
    center = Offset(size.width * 0.25f, size.height * 0.15f),
    radius = size.width * 1.134f,
)

private val DoorShape = GenericShape { size, _ ->
    addOval(Rect(Offset(size.width / 2, size.height / 2), size.width * DOOR_RADIUS / GRID))
}
