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
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.shape.GenericShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.testTag
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.ui.theme.LocalMotionAllowed
import app.wattlark.attendant.ui.theme.PictureColors
import app.wattlark.attendant.ui.theme.PictureShape

const val MOVING_TAG = "picture-moving"

private val products = listOf(PictureColors.Product0, PictureColors.Product1, PictureColors.Product2)

/** A product's colour comes from its id, so it is the same on every screen and never changes. */
fun pictureColors(kind: ItemKind, itemId: String): PictureColors = when (kind) {
    ItemKind.Washer -> PictureColors.Washer
    ItemKind.Dryer -> PictureColors.Dryer
    ItemKind.Service -> PictureColors.Service
    ItemKind.Product -> products[itemId.sumOf { it.code } % products.size]
}

fun pictureMoves(running: Boolean, motionAllowed: Boolean) = running && motionAllowed

/**
 * The drawing of an item or machine. It has no meaning for screen readers: the text beside it names
 * the item. [framed] adds the coloured square; without it only the object is drawn.
 */
@Composable
fun Picture(
    kind: ItemKind,
    colors: PictureColors,
    modifier: Modifier = Modifier,
    running: Boolean = false,
    framed: Boolean = true,
) {
    val moves = pictureMoves(running, LocalMotionAllowed.current) && kind in setOf(ItemKind.Washer, ItemKind.Dryer)
    val frame = if (framed) Modifier.clip(PictureShape).gradient(colors) else Modifier
    Box(modifier = modifier.aspectRatio(1f).then(frame)) {
        if (!moves) {
            Spacer(Modifier.fillMaxSize().pieces { stillPicture(kind, colors) })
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

/** From the top left, as far as the opposite corner. */
private fun Modifier.gradient(colors: PictureColors): Modifier = drawWithCache {
    val brush = Brush.radialGradient(
        listOf(colors.light, colors.dark),
        center = Offset(size.width * 0.25f, size.height * 0.15f),
        radius = size.width * 1.134f,
    )
    onDrawBehind { drawRect(brush) }
}

private val DoorShape = GenericShape { size, _ ->
    addOval(Rect(Offset(size.width / 2, size.height / 2), size.width * DOOR_RADIUS / GRID))
}
