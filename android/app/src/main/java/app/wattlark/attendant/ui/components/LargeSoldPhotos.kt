package app.wattlark.attendant.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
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
import app.wattlark.attendant.ui.lock.WindowUse
import app.wattlark.attendant.ui.offline.OfflineBar
import app.wattlark.attendant.ui.theme.AppColors

/** The photos of what was sold as [name] over the sheet that they are in, one at a time; a swipe goes to the next. */
@Composable
fun LargeSoldPhotos(name: String, photos: List<ItemPhoto>, first: Int, from: ShownPhotos, onClose: () -> Unit) =
    Dialog(onClose, DialogProperties(usePlatformDefaultWidth = false, decorFitsSystemWindows = false)) {
        WindowUse()
        val pager = rememberPagerState(first) { photos.size }
        Column(modifier = Modifier.fillMaxSize().background(Color.Black).topInset().navigationBarsPadding()) {
            BackBar(stringResource(R.string.service_photo_title, name), stringResource(R.string.service_photo_close), onClose)
            HorizontalPager(pager, modifier = Modifier.weight(1f)) { at ->
                photos.getOrNull(at)?.let { LargeSoldPhoto(it, stringResource(R.string.service_photo_spoken, at + 1, photos.size, name), from) }
            }
            OfflineBar()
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
