package app.wattlark.attendant.ui.components

import androidx.compose.foundation.Image
import androidx.compose.foundation.gestures.rememberTransformableState
import androidx.compose.foundation.gestures.transformable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.isSpecified
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.semantics.SemanticsPropertyKey
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.center
import androidx.compose.ui.unit.toOffset

private const val MOST_ENLARGED = 5f

/** How many times larger the photo is shown than it fits, for the tests. */
val Enlarged = SemanticsPropertyKey<Float>("Enlarged")

/** All of the photo; two fingers enlarge it, and then one moves it. */
@Composable
fun EnlargeablePhoto(jpeg: ByteArray, spoken: String, modifier: Modifier = Modifier) {
    val photo = rememberPicture(jpeg)
    if (photo == PhotoNow.NotHere) return
    var scale by remember(jpeg) { mutableFloatStateOf(1f) }
    var offset by remember(jpeg) { mutableStateOf(Offset.Zero) }
    var size by remember { mutableStateOf(IntSize.Zero) }
    val fingers = rememberTransformableState { centroid, zoom, pan, _ ->
        val before = scale
        scale = (scale * zoom).coerceIn(1f, MOST_ENLARGED)
        // What is between the fingers stays between them.
        val fromCentre = if (centroid.isSpecified) centroid - size.center.toOffset() else Offset.Zero
        val moved = fromCentre - (fromCentre - offset) * (scale / before) + pan
        val farthest = Offset(size.width.toFloat(), size.height.toFloat()) * ((scale - 1) / 2)
        offset = Offset(moved.x.coerceIn(-farthest.x, farthest.x), moved.y.coerceIn(-farthest.y, farthest.y))
    }
    Box(modifier = modifier.fillMaxWidth().clipToBounds().onSizeChanged { size = it }) {
        photo.pictureOrNull?.let { picture ->
            Image(
                picture,
                spoken,
                modifier = Modifier
                    .fillMaxSize()
                    .transformable(fingers, canPan = { scale > 1f })
                    .semantics { this[Enlarged] = scale }
                    .graphicsLayer {
                        scaleX = scale
                        scaleY = scale
                        translationX = offset.x
                        translationY = offset.y
                    },
            )
        }
    }
}
