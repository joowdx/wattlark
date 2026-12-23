package app.wattlark.attendant.ui.components

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Matrix
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Fill
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.vector.PathParser
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.ui.theme.PictureColors

/** The mock-up's drawings on a 100 x 100 grid (research R16). */
internal const val GRID = 100f
internal const val DOOR_RADIUS = 28f

/** How far a wave or heat line slides before it looks the same again, on the grid. */
internal const val WAVE_LENGTH = 36f
internal const val HEAT_LENGTH = 56f

internal class Piece(private val path: Path, private val color: Color, private val alpha: Float = 1f, private val stroke: Float? = null) {
    fun draw(scope: DrawScope) = scope.drawPath(
        path,
        color,
        alpha,
        if (stroke == null) Fill else Stroke(stroke, cap = StrokeCap.Round),
    )
}

internal fun DrawScope.drawPieces(pieces: List<Piece>) = scale(size.width / GRID, size.height / GRID, Offset.Zero) {
    pieces.forEach { it.draw(this) }
}

internal fun stillPicture(kind: ItemKind, colors: PictureColors): List<Piece> = when (kind) {
    ItemKind.Washer -> door(colors) + water(colors) + bubbles() + shine()
    ItemKind.Dryer -> door(colors) + List(HEAT_LINES) { heat(it, colors) } + shine()
    ItemKind.Product -> sachet(colors)
    ItemKind.Service -> listOf(star(45f, 55f, 34f, 0.96f), star(78f, 24f, 14f, 0.8f), star(80f, 76f, 9f, 0.6f))
}

internal fun door(colors: PictureColors) = listOf(
    Piece(circle(50f, 50f, 42f), Color.White, 0.25f),
    Piece(circle(50f, 50f, 36f), Color.White),
    Piece(circle(50f, 50f, DOOR_RADIUS), colors.dark),
)

private fun water(colors: PictureColors) = listOf(
    Piece(path("M23 52q9-8 18 0t18 0 18 0A27 27 0 0 1 23 52Z"), colors.light),
    Piece(path("M25 60q9-7 18 0t18 0 13 0A27 27 0 0 1 25 60Z"), Color.White, 0.35f),
)

internal fun bubbles() = listOf(
    Piece(circle(42f, 38f, 4f), Color.White, 0.8f),
    Piece(circle(57f, 34f, 2.6f), Color.White, 0.7f),
    Piece(circle(60f, 43f, 3f), Color.White, 0.5f),
)

internal fun shine() = listOf(Piece(path("M29 42a23 23 0 0 1 12-13"), Color.White, 0.8f, stroke = 3f))

/** Water wide enough to slide by [WAVE_LENGTH] and tilt without showing its ends inside the door. */
internal fun backWave(colors: PictureColors) = Piece(wave(52f), colors.light)

internal fun frontWave() = Piece(wave(60f), Color.White, 0.35f)

private fun wave(top: Float) = path("M-49 ${top}q9-8 18 0${"t18 0".repeat(10)}V140H-49Z")

internal const val HEAT_LINES = 3

/** Still when [copies] is 1; a second copy one [HEAT_LENGTH] below lets the line rise for ever. */
internal fun heat(line: Int, colors: PictureColors, copies: Int = 1): Piece {
    val x = 38 + 12 * line
    val height = if (line == 1) 34 else 28
    val lines = (0 until copies).joinToString("") { "M$x ${66 + it * HEAT_LENGTH}c-8-8 7-13 0-$height" }
    return Piece(path(lines), if (line == 1) Color(0xFFFFE0A3) else colors.light, stroke = 5.5f)
}

private fun sachet(colors: PictureColors): List<Piece> {
    val top = (0..8).joinToString("") { "L${28 + it * 5.5} ${if (it % 2 == 1) 12 else 16}" }
    val bottom = (0..8).joinToString("") { "L${72 - it * 5.5} ${if (it % 2 == 1) 88 else 84}" }
    return listOf(
        Piece(tilted("M28 16${top}L72 84${bottom}Z"), Color.White, 0.95f),
        Piece(tilted("M28 30H72V70H28Z"), colors.light),
        Piece(circle(50f, 50f, 13f), Color.White),
        Piece(tilted("M50 40c5 7 8 10 8 14a8 8 0 0 1-16 0c0-4 3-7 8-14Z"), colors.dark),
        Piece(tilted("M28 23H72M28 77H72"), colors.light, 0.6f, stroke = 1.5f),
        Piece(tilted("M60 16h7v68h-7z"), Color.White, 0.22f),
    )
}

private fun star(x: Float, y: Float, r: Float, alpha: Float): Piece {
    val near = r * 0.14f
    val star = Path().apply {
        moveTo(x, y - r)
        quadraticTo(x + near, y - near, x + r, y)
        quadraticTo(x + near, y + near, x, y + r)
        quadraticTo(x - near, y + near, x - r, y)
        quadraticTo(x - near, y - near, x, y - r)
        close()
    }
    return Piece(star, Color.White, alpha)
}

private fun path(data: String): Path = PathParser().parsePathString(data).toPath()

private fun tilted(data: String): Path = path(data).apply {
    translate(Offset(-50f, -50f))
    transform(Matrix().apply { rotateZ(-10f) })
    translate(Offset(50f, 50f))
}

private fun circle(x: Float, y: Float, r: Float) = Path().apply { addOval(Rect(Offset(x, y), r)) }
