package app.wattlark.attendant.ui.components

import androidx.annotation.StringRes
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.ItemPhoto
import app.wattlark.attendant.api.NoPhoto
import app.wattlark.attendant.api.PhotoState
import app.wattlark.attendant.photos.ShownPhotos
import app.wattlark.attendant.sale.SoldOne
import app.wattlark.attendant.ui.theme.AppColors

/** It never came, or was erased. */
internal val ItemPhoto.isGone get() = state == PhotoState.Missing || state == PhotoState.Erased

/** What is said of a photo that cannot be shown. */
@get:StringRes
internal val ItemPhoto.whyNotShown: Int
    get() = when (state) {
        PhotoState.Missing -> R.string.service_photo_missing
        PhotoState.Erased -> R.string.service_photo_erased
        PhotoState.Here -> R.string.service_photo_connect
        PhotoState.Waiting, PhotoState.None -> R.string.service_photo_elsewhere
    }

@get:StringRes
private val NoPhoto.words: Int
    get() = when (this) {
        NoPhoto.Camera -> R.string.service_photo_none_camera
        NoPhoto.Space -> R.string.service_photo_none_space
        NoPhoto.Skipped -> R.string.service_photo_none_skipped
    }

/** What can be done with the photos of one single item of an order while they can change. */
class PhotoChange(val onTake: () -> Unit, val onTakeAgain: (ItemPhoto) -> Unit, val onRemove: (ItemPhoto) -> Unit)

/** The row of [one]: its photos, small, and what became of those that are gone; a tap opens one large. Without [change] they are only shown. Its [addOns] are above them. */
@Composable
fun SoldPhotos(one: SoldOne, from: ShownPhotos, change: PhotoChange? = null, addOns: RowAddOns? = null) {
    val (gone, standing) = one.photos.partition { it.isGone }
    val size = photoSize()
    val now = standing.map { rememberSmallPhoto(it, from, atLeast = size) }
    var open by rememberSaveable { mutableStateOf<Int?>(null) }
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        ItemPhotos(
            ItemRow(one.label, one.number, standing.size, lacksPhoto = change != null && one.asksPhoto == Asks.Required, one.noPhoto?.let { stringResource(it.words) }),
            onOpen = { open = it },
            onTake = change?.onTake?.takeUnless { one.areAll },
            onRemove = null,
            addOns = addOns,
        ) { at, _ -> SmallSoldPhoto(now[at]) }
        val away = standing.filterIndexed { at, _ -> now[at] == PhotoNow.NotHere }
        (gone + away).map { it.whyNotShown }.distinct().forEach { PhotoWords(it) }
    }
    open?.takeIf { it in standing.indices }?.let { LargeSoldPhotos(one, standing, it, from, change, onClose = { open = null }) }
}

@Composable
private fun SmallSoldPhoto(now: PhotoNow) = when (now) {
    is PhotoNow.Here -> Image(now.picture, contentDescription = null, contentScale = ContentScale.Crop, modifier = Modifier.fillMaxSize())
    PhotoNow.NotHere -> Icon(painterResource(R.drawable.ic_camera), contentDescription = null, tint = AppColors.SecondaryText)
    PhotoNow.NotYet -> Unit
}

@Composable
private fun PhotoWords(@StringRes words: Int) =
    Text(stringResource(words), style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText)
