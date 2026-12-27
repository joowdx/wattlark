package app.wattlark.attendant.ui.queue

import androidx.annotation.DrawableRes
import androidx.annotation.StringRes
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.queue.Stage

private class Sign(@DrawableRes val drawing: Int, val ground: Color)

@get:StringRes
val Stage.label: Int
    get() = when (this) {
        Stage.ToWash -> R.string.stage_to_wash
        Stage.Washing -> R.string.stage_washing
        Stage.ToDry -> R.string.stage_to_dry
        Stage.Drying -> R.string.stage_drying
        Stage.ToFold -> R.string.stage_to_fold
        Stage.ToDo -> R.string.stage_to_do
        Stage.InProgress -> R.string.stage_in_progress
        Stage.Ready -> R.string.stage_ready
        Stage.Released -> R.string.stage_released
    }

private val Stage.sign: Sign
    get() = when (this) {
        Stage.ToWash -> Sign(R.drawable.ic_stage_to_wash, Color(0xFF3A3A3A))
        Stage.Washing -> Sign(R.drawable.ic_stage_washing, Color(0xFF0B2C70))
        Stage.ToDry -> Sign(R.drawable.ic_stage_to_dry, Color(0xFF14514F))
        Stage.Drying -> Sign(R.drawable.ic_stage_drying, Color(0xFF7D2013))
        Stage.ToFold -> Sign(R.drawable.ic_stage_to_fold, Color(0xFF5A3A86))
        Stage.ToDo -> Sign(R.drawable.ic_stage_to_do, Color(0xFF3A3A3A))
        Stage.InProgress -> Sign(R.drawable.ic_stage_in_progress, Color(0xFF6B3A7A))
        Stage.Ready -> Sign(R.drawable.ic_stage_ready, Color(0xFF0F5C2C))
        Stage.Released -> Sign(R.drawable.ic_stage_released, Color(0xFF3A3A3A))
    }

private const val STAIRS = 5

/** The step number [at] of a queue: a stair that is lit up to it. */
@Composable
fun StairSign(at: Int, modifier: Modifier = Modifier) = Canvas(
    modifier.background(Stage.InProgress.sign.ground, RoundedCornerShape(8.dp)).padding(4.dp).size(28.dp),
) {
    val unit = size.width / 32
    repeat(STAIRS) { stair ->
        drawRoundRect(
            Color.White.copy(alpha = if (stair < at) 1f else 0.3f),
            topLeft = Offset(unit * (5 + stair * 4.6f), unit * (20 - stair * 3.2f)),
            size = Size(unit * 3.4f, unit * (6 + stair * 3.2f)),
            cornerRadius = CornerRadius(unit),
        )
    }
}

/** Each stage has a drawing of its own shape, so the groups are told apart without colour (014 FR-029). */
@Composable
fun StageSign(stage: Stage, modifier: Modifier = Modifier) = Icon(
    painterResource(stage.sign.drawing),
    contentDescription = null,
    tint = Color.White,
    modifier = modifier.background(stage.sign.ground, RoundedCornerShape(8.dp)).padding(4.dp).size(28.dp),
)
