package app.wattlark.attendant.ui.signin

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.PictureColors

internal val CollageHeight = 330.dp

private val washer = ItemKind.Washer to PictureColors.Washer
private val dryer = ItemKind.Dryer to PictureColors.Dryer
private val violet = ItemKind.Product to PictureColors.Product0
private val pink = ItemKind.Product to PictureColors.Product1
private val blue = ItemKind.Product to PictureColors.Product2
private val service = ItemKind.Service to PictureColors.Service

private val rows = listOf(
    listOf(washer, dryer, violet, pink),
    listOf(blue, service, violet, washer),
    listOf(service, pink, dryer, blue),
    listOf(washer, violet, blue, dryer),
)

/** Decoration above the sign-in form: tilted item pictures that fade into the background. */
@Composable
internal fun Collage() {
    Box(
        modifier = Modifier
            .fillMaxWidth()
            .height(CollageHeight)
            .clipToBounds()
            .drawWithContent {
                drawContent()
                drawRect(Brush.verticalGradient(0f to AppColors.Background.copy(alpha = 0.05f), 0.94f to AppColors.Background))
            }
            .clearAndSetSemantics {},
    ) {
        Column(
            verticalArrangement = Arrangement.spacedBy(12.dp),
            modifier = Modifier
                .fillMaxWidth()
                .wrapContentHeight(Alignment.Top, unbounded = true)
                .graphicsLayer {
                    rotationZ = -14f
                    scaleX = 1.3f
                    scaleY = 1.3f
                    transformOrigin = TransformOrigin(0.5f, 0.4f)
                },
        ) {
            rows.forEach { row ->
                Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    row.forEach { (kind, colors) -> Picture(kind, colors, Modifier.weight(1f).aspectRatio(1f)) }
                }
            }
        }
    }
}
