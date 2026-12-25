package app.wattlark.attendant.ui.camera

import android.graphics.Bitmap
import androidx.activity.compose.BackHandler
import androidx.annotation.StringRes
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.LifecycleResumeEffect
import app.wattlark.attendant.R
import app.wattlark.attendant.photos.smallerPicture
import app.wattlark.attendant.sale.AskingItem
import app.wattlark.attendant.ui.components.BackBar
import app.wattlark.attendant.ui.components.ConfirmSheet
import app.wattlark.attendant.ui.components.NoticeText
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.SmallPhotos
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.components.topInset
import app.wattlark.attendant.ui.sale.SalePhotos
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/**
 * Shows what the camera sees and gives each picture that is taken while it is enabled, or says that the camera cannot be
 * used. It also says while a picture is on its way.
 */
typealias PhotoFinder = @Composable (enabled: Boolean, onTaking: (Boolean) -> Unit, onTaken: (Bitmap) -> Unit, onRefused: () -> Unit) -> Unit

/** Why there is no camera, in [words]. */
private enum class NoCamera(@get:StringRes val words: Int) {
    NotAllowed(R.string.service_photo_camera_refused),
    Missing(R.string.service_photo_camera_missing),
}

private val FootWidth = 320.dp

@Composable
fun BackCamera(enabled: Boolean, onTaking: (Boolean) -> Unit, onTaken: (Bitmap) -> Unit, onRefused: () -> Unit) =
    CameraAllowed(onRefused) { Viewfinder(onTaken, onRefused, enabled, onTaking) }

/** The back camera in full screen for the photos of one [item] of the sale (021 US2). Each picture is made smaller at once. */
@Composable
fun ServicePhotoCamera(item: AskingItem, canTake: Boolean, photos: SalePhotos, finder: PhotoFinder) {
    var picture by remember { mutableStateOf<Bitmap?>(null) }
    var taking by remember { mutableStateOf(false) }
    var noCamera by rememberSaveable { mutableStateOf<NoCamera?>(null) }
    val context = LocalContext.current
    val working = taking || picture != null
    LaunchedEffect(picture) {
        picture?.let { large -> photos.taken(withContext(Dispatchers.Default) { smallerPicture(large) }) }
        picture = null
    }
    // It may have been allowed in the settings meanwhile.
    LifecycleResumeEffect(context) {
        if (noCamera == NoCamera.NotAllowed && context.allowsCamera()) noCamera = null
        onPauseOrDispose {}
    }
    val back = { if (!working) photos.back() }
    BackHandler(onBack = back)

    val view = @Composable { modifier: Modifier ->
        Box(contentAlignment = Alignment.Center, modifier = modifier) {
            val missing = noCamera
            when {
                !canTake -> NoticeText(stringResource(if (item.photos.areAll) R.string.service_photo_all else R.string.service_photo_sale_full), Modifier.padding(ScreenMargin))
                missing != null -> NoticeText(stringResource(missing.words), Modifier.padding(ScreenMargin))
                else -> finder(!working, { taking = it }, { picture = it }) { noCamera = if (context.allowsCamera()) NoCamera.Missing else NoCamera.NotAllowed }
            }
        }
    }
    Column(modifier = Modifier.fillMaxSize().background(Color.Black).topInset()) {
        BackBar(stringResource(R.string.service_photo_title, item.item.name), stringResource(R.string.service_photo_back), back)
        BoxWithConstraints {
            if (maxWidth > maxHeight) {
                Row {
                    view(Modifier.weight(1f))
                    Foot(item, working, photos, Modifier.width(FootWidth).verticalScroll(rememberScrollState()))
                }
            } else {
                Column {
                    view(Modifier.weight(1f).fillMaxWidth())
                    Foot(item, working, photos)
                }
            }
        }
    }
}

/** What was taken so far, and the one way on that fits. */
@Composable
private fun Foot(item: AskingItem, working: Boolean, photos: SalePhotos, modifier: Modifier = Modifier) {
    Column(verticalArrangement = Arrangement.spacedBy(12.dp), modifier = modifier.padding(horizontal = ScreenMargin, vertical = 12.dp)) {
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) { SmallPhotos(item) }
        when {
            item.photos.taken.isNotEmpty() -> WideButton(stringResource(R.string.service_photo_done), photos::goOn, busy = working)
            item.lacksPhoto -> CameraDoesNotWork(photos::cameraDoesNotWork, enabled = !working)
            item.photos.noPhoto == null -> OutlinedPill(stringResource(R.string.service_photo_skip), photos::goOn, Modifier.fillMaxWidth(), enabled = !working)
        }
    }
}

@Composable
private fun CameraDoesNotWork(onRecordWithout: () -> Unit, enabled: Boolean) {
    var asking by rememberSaveable { mutableStateOf(false) }
    OutlinedPill(stringResource(R.string.service_photo_no_camera), { asking = true }, Modifier.fillMaxWidth(), enabled)
    if (asking) {
        ConfirmSheet(
            title = stringResource(R.string.service_photo_record_without),
            confirmLabel = stringResource(R.string.service_photo_without),
            onConfirm = {
                asking = false
                onRecordWithout()
            },
            onDismiss = { asking = false },
            message = stringResource(R.string.service_photo_owner_sees),
        )
    }
}
