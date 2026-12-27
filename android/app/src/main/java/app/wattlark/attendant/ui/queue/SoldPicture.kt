package app.wattlark.attendant.ui.queue

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.api.ItemPhoto
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.api.machine
import app.wattlark.attendant.photos.ShownPhotos
import app.wattlark.attendant.ui.components.PhotoNow
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.components.isGone
import app.wattlark.attendant.ui.components.rememberSmallPhoto
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.LocalTablet
import app.wattlark.attendant.ui.theme.PillShape
import app.wattlark.attendant.ui.theme.PriceListPictures

internal val List<SoldItem>.photosToShow: List<ItemPhoto>
    get() = flatMap { it.photos }.filterNot { it.isGone }

/** A wash that was photographed has its picture in the row too; the others have no need of one. */
internal val Order.photographedLaundry: List<SoldItem>
    get() = items.filter { it.kind.machine != null && !it.photos.all(ItemPhoto::isGone) }

/** The first photo of what was brought, with how many there are, or else the picture of the item (021 AS4-5). */
@Composable
fun SoldPicture(sold: List<SoldItem>, pictures: PriceListPictures, from: ShownPhotos, modifier: Modifier = Modifier, size: Dp = if (LocalTablet.current) 104.dp else 72.dp) {
    val item = sold.firstOrNull() ?: return
    val photos = sold.photosToShow
    val photo = photos.firstOrNull()?.let { rememberSmallPhoto(it, from, atLeast = size) } ?: PhotoNow.NotHere
    Box(modifier = modifier.size(size).clip(RoundedCornerShape(8.dp)).background(AppColors.Control)) {
        when (photo) {
            is PhotoNow.Here -> Image(photo.picture, contentDescription = null, contentScale = ContentScale.Crop, modifier = Modifier.fillMaxSize())
            PhotoNow.NotHere -> Picture(pictures.of(item.itemId.orEmpty(), item.kind), Modifier.fillMaxSize())
            PhotoNow.NotYet -> Unit
        }
        if (photos.size > 1) {
            Text(
                photos.size.toString(),
                style = MaterialTheme.typography.labelLarge,
                color = Color.White,
                modifier = Modifier.align(Alignment.BottomEnd).padding(4.dp).background(Color.Black.copy(alpha = 0.72f), PillShape).padding(horizontal = 8.dp),
            )
        }
    }
}
