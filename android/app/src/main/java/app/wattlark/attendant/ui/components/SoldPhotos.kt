package app.wattlark.attendant.ui.components

import androidx.annotation.StringRes
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.ItemPhoto
import app.wattlark.attendant.api.NoPhoto
import app.wattlark.attendant.api.PhotoState
import app.wattlark.attendant.photos.ShownPhotos
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.LocalTablet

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

/** The photos of what was sold as [name], small, and what became of the others; a tap opens one large. */
@Composable
fun SoldPhotos(name: String, photos: List<ItemPhoto>, from: ShownPhotos, noPhoto: NoPhoto? = null) {
    if (photos.isEmpty() && noPhoto == null) return
    var open by rememberSaveable { mutableStateOf<Int?>(null) }
    Column(verticalArrangement = Arrangement.spacedBy(4.dp), modifier = Modifier.padding(top = 4.dp)) {
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            photos.forEachIndexed { at, photo ->
                if (!photo.isGone) SmallSoldPhoto(photo, stringResource(R.string.service_photo_spoken, at + 1, photos.size, name), from, onOpen = { open = at })
            }
        }
        photos.filter { it.isGone }.map { it.whyNotShown }.distinct().forEach { PhotoWords(it) }
        noPhoto?.let { PhotoWords(it.words) }
    }
    open?.let { LargeSoldPhotos(name, photos, it, from, onClose = { open = null }) }
}

@Composable
private fun SmallSoldPhoto(photo: ItemPhoto, spoken: String, from: ShownPhotos, onOpen: () -> Unit) {
    val size = if (LocalTablet.current) 104.dp else 72.dp
    val now = rememberSmallPhoto(photo, from, atLeast = size)
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Box(
            contentAlignment = Alignment.Center,
            modifier = Modifier
                .size(size)
                .clip(MaterialTheme.shapes.small)
                .background(AppColors.Control)
                .clickable(role = Role.Button, onClick = onOpen)
                .semantics { contentDescription = spoken },
        ) {
            when (now) {
                is PhotoNow.Here -> Image(now.picture, contentDescription = null, contentScale = ContentScale.Crop, modifier = Modifier.fillMaxSize())
                PhotoNow.NotHere -> Icon(painterResource(R.drawable.ic_camera), contentDescription = null, tint = AppColors.SecondaryText)
                PhotoNow.NotYet -> Unit
            }
        }
        if (now == PhotoNow.NotHere) PhotoWords(photo.whyNotShown)
    }
}

@Composable
private fun PhotoWords(@StringRes words: Int) =
    Text(stringResource(words), style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText)
