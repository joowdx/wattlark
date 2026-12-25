package app.wattlark.attendant.ui.components

import android.graphics.BitmapFactory
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.api.IconBackground
import app.wattlark.attendant.records.KeptIcon
import java.util.Base64

/** The name of the shop's icon for the tests. */
const val SHOP_MARK = "shop mark"

/** Of the side, free on each side of the picture. */
private const val FREE = 0.07f

/** The shop's icon, ready to draw. */
class ShopPicture(val image: ImageBitmap, val background: Color)

/** Null without an icon, and for one that cannot be read. */
@Composable
fun rememberShopPicture(icon: KeptIcon?): ShopPicture? = remember(icon) {
    icon?.let { kept ->
        val webp = Base64.getDecoder().decode(kept.picture)
        BitmapFactory.decodeByteArray(webp, 0, webp.size)?.let {
            // It is drawn several times smaller than it is, where thin lines would break up.
            it.setHasMipMap(true)
            ShopPicture(it.asImageBitmap(), kept.background.color)
        }
    }
}

private val IconBackground.color
    get() = when (this) {
        IconBackground.White -> Color.White
        IconBackground.Black -> Color.Black
        IconBackground.Transparent -> Color.Transparent
    }

/** The shop's icon, whole and centred. It is not read out: the shop's name stands beside it. */
@Composable
fun ShopMark(picture: ShopPicture, modifier: Modifier = Modifier, side: Dp = 40.dp, corner: Dp = 10.dp) = Image(
    picture.image,
    contentDescription = null,
    modifier = modifier
        .testTag(SHOP_MARK)
        .size(side)
        .clip(RoundedCornerShape(corner))
        .background(picture.background)
        .padding(side * FREE),
)
