package app.wattlark.attendant.ui.theme

import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Shapes
import androidx.compose.ui.unit.dp

/** Fields and messages 8 dp, cards 10 dp, the top of a sheet 18 dp. */
val AttendantShapes = Shapes(
    extraSmall = RoundedCornerShape(8.dp),
    small = RoundedCornerShape(8.dp),
    medium = RoundedCornerShape(10.dp),
    large = RoundedCornerShape(10.dp),
    extraLarge = RoundedCornerShape(18.dp),
)

val PictureShape = RoundedCornerShape(6.dp)

/** Buttons and chips are fully rounded. */
val PillShape = RoundedCornerShape(percent = 50)
