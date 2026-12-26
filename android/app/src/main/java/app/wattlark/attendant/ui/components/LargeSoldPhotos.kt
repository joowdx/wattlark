package app.wattlark.attendant.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.R
import app.wattlark.attendant.api.ItemPhoto
import app.wattlark.attendant.photos.ShownPhotos
import app.wattlark.attendant.sale.SoldOne
import app.wattlark.attendant.ui.lock.WindowUse
import app.wattlark.attendant.ui.offline.OfflineBar
import app.wattlark.attendant.ui.theme.AppColors

/** The [photos] of [one] over the sheet that they are in, one at a time; a swipe goes to the next. */
@Composable
fun LargeSoldPhotos(one: SoldOne, photos: List<ItemPhoto>, first: Int, from: ShownPhotos, change: PhotoChange?, onClose: () -> Unit) =
    Dialog(onClose, DialogProperties(usePlatformDefaultWidth = false, decorFitsSystemWindows = false)) {
        WindowUse()
        val pager = rememberPagerState(first) { photos.size }
        Column(modifier = Modifier.fillMaxSize().background(Color.Black).topInset().navigationBarsPadding()) {
            BackBar(stringResource(R.string.service_photo_title, one.label), stringResource(R.string.service_photo_close), onClose)
            HorizontalPager(pager, modifier = Modifier.weight(1f)) { at ->
                photos.getOrNull(at)?.let { LargeSoldPhoto(it, stringResource(R.string.service_photo_spoken, at + 1, photos.size, one.label), from) }
            }
            change?.let { ChangePhoto(it, one.needsItsPhoto, { photos.getOrNull(pager.currentPage) }, onClose) }
            OfflineBar()
        }
    }

/** For the photo on screen; the only one of an item that [needsIt] can only be replaced. */
@Composable
private fun ChangePhoto(change: PhotoChange, needsIt: Boolean, photo: () -> ItemPhoto?, onClose: () -> Unit) {
    val closing = { does: (ItemPhoto) -> Unit ->
        val shown = photo()
        onClose()
        shown?.let(does) ?: Unit
    }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(horizontal = ScreenMargin, vertical = 12.dp)) {
        if (needsIt) Text(stringResource(R.string.order_photo_needed), style = MaterialTheme.typography.bodyMedium, color = AppColors.SecondaryText)
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
            OutlinedPill(stringResource(R.string.pay_take_again), { closing(change.onTakeAgain) }, Modifier.weight(1f))
            OutlinedPill(stringResource(R.string.sale_remove), { closing(change.onRemove) }, Modifier.weight(1f), enabled = !needsIt)
        }
    }
}

/** [isLarge] is false for the small one, which is shown until the large one is here. */
private class Shown(val jpeg: ByteArray, val isLarge: Boolean)

private class LargeNow(val shown: Shown?, val isDone: Boolean)

@Composable
private fun LargeSoldPhoto(photo: ItemPhoto, spoken: String, from: ShownPhotos) {
    val connected by from.connected.collectAsStateWithLifecycle(null)
    val now by produceState(LargeNow(null, isDone = false), photo, connected) {
        if (value.shown?.isLarge == true) return@produceState
        val small = value.shown ?: from.small(photo)?.let { Shown(it, isLarge = false) }
        value = LargeNow(small, isDone = false)
        value = LargeNow(from.large(photo)?.let { Shown(it, isLarge = true) } ?: small, isDone = true)
    }
    val shown = now.shown
    Column(modifier = Modifier.fillMaxSize()) {
        Box(contentAlignment = Alignment.Center, modifier = Modifier.weight(1f).fillMaxWidth()) {
            when {
                shown != null -> EnlargeablePhoto(shown.jpeg, spoken, Modifier.fillMaxSize())
                now.isDone -> LargePhotoWords(stringResource(photo.whyNotShown))
                else -> BusyIndicator()
            }
        }
        if (now.isDone && shown?.isLarge == false) LargePhotoWords(stringResource(R.string.service_photo_connect_larger))
    }
}

@Composable
private fun LargePhotoWords(words: String) = Text(
    words,
    style = MaterialTheme.typography.bodyLarge,
    color = AppColors.Text,
    textAlign = TextAlign.Center,
    modifier = Modifier.fillMaxWidth().padding(horizontal = ScreenMargin, vertical = 12.dp),
)
