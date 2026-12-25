package app.wattlark.attendant.ui.pay

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.Matrix
import android.util.Size
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.camera.core.CameraSelector
import androidx.camera.core.ImageCapture
import androidx.camera.core.ImageCaptureException
import androidx.camera.core.ImageProxy
import androidx.camera.core.resolutionselector.ResolutionSelector
import androidx.camera.core.resolutionselector.ResolutionStrategy
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.lifecycle.awaitInstance
import androidx.camera.view.CameraController
import androidx.camera.view.LifecycleCameraController
import androidx.camera.view.PreviewView
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.LocalLifecycleOwner
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.components.BackBar
import app.wattlark.attendant.ui.components.NoticeText
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.topInset
import kotlin.coroutines.resume
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.asExecutor
import kotlinx.coroutines.launch
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlinx.coroutines.withContext

/** Takes one photo, says that the tablet's camera cannot be used, or goes back without one. */
typealias TakePhoto = @Composable (onTaken: (Bitmap) -> Unit, onRefused: () -> Unit, onBack: () -> Unit) -> Unit

/** About 8 megapixels: small print can be read, and the picture fits in the app's memory. */
private val LARGEST = Size(3264, 2448)
private const val DISABLED_ALPHA = 0.4f

/** The back camera in full screen for one photo, which stays in memory (015 research R11). It asks for the permission first. */
@Composable
fun ReceiptCamera(onTaken: (Bitmap) -> Unit, onRefused: () -> Unit, onBack: () -> Unit) {
    val context = LocalContext.current
    var granted by remember {
        mutableStateOf(ContextCompat.checkSelfPermission(context, Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED)
    }
    val permission = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { allowed ->
        granted = allowed
        if (!allowed) onRefused()
    }
    // A screen made anew while the tablet asks still gets that answer; asking again would count as refused.
    var asked by rememberSaveable { mutableStateOf(false) }
    LaunchedEffect(Unit) {
        if (!granted && !asked) {
            asked = true
            permission.launch(Manifest.permission.CAMERA)
        }
    }

    BackHandler(onBack = onBack)
    Column(modifier = Modifier.fillMaxSize().background(Color.Black).topInset()) {
        BackBar(stringResource(R.string.pay_photograph), stringResource(R.string.pay_photo_back), onBack)
        if (granted) Viewfinder(onTaken, onRefused)
    }
}

@Composable
private fun Viewfinder(onTaken: (Bitmap) -> Unit, onUnavailable: () -> Unit) {
    val context = LocalContext.current
    val lifecycleOwner = LocalLifecycleOwner.current
    val unavailable by rememberUpdatedState(onUnavailable)
    val taken by rememberUpdatedState(onTaken)
    val scope = rememberCoroutineScope()
    val controller = remember { receiptController(context) }
    var ready by remember { mutableStateOf(false) }
    var failed by remember { mutableStateOf(false) }

    LaunchedEffect(lifecycleOwner) {
        val cameras = ProcessCameraProvider.awaitInstance(context)
        // The controller works on the main thread only.
        withContext(Dispatchers.Main) {
            if (cameras.hasCamera(CameraSelector.DEFAULT_BACK_CAMERA)) {
                controller.bindToLifecycle(lifecycleOwner)
                ready = true
            } else {
                unavailable()
            }
        }
    }
    // Leaving the screen lets go of the camera, whose light would otherwise stay on.
    DisposableEffect(controller) { onDispose { controller.unbind() } }

    val shutter = @Composable {
        Shutter(enabled = ready) {
            ready = false
            scope.launch {
                val photo = controller.photo()
                failed = photo == null
                ready = true
                photo?.let { taken(it) }
            }
        }
    }
    BoxWithConstraints {
        if (maxWidth > maxHeight) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Preview(controller, failed, Modifier.weight(1f).fillMaxHeight())
                shutter()
            }
        } else {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Preview(controller, failed, Modifier.weight(1f).fillMaxWidth())
                shutter()
            }
        }
    }
}

@Composable
private fun Preview(controller: CameraController, failed: Boolean, modifier: Modifier) = Box(modifier = modifier) {
    AndroidView(factory = { PreviewView(it).also { view -> view.controller = controller } }, modifier = Modifier.fillMaxSize())
    if (failed) {
        NoticeText(
            stringResource(R.string.pay_no_photo_taken),
            Modifier.align(Alignment.BottomCenter).background(Color.Black).padding(horizontal = ScreenMargin, vertical = 8.dp),
        )
    }
}

@Composable
private fun Shutter(enabled: Boolean, onClick: () -> Unit) {
    val spoken = stringResource(R.string.pay_take_photo)
    Box(
        modifier = Modifier
            .padding(16.dp)
            .size(76.dp)
            .alpha(if (enabled) 1f else DISABLED_ALPHA)
            .border(4.dp, Color.White, CircleShape)
            .padding(8.dp)
            .clip(CircleShape)
            .background(Color.White)
            .clickable(enabled = enabled, role = Role.Button, onClick = onClick)
            .semantics { contentDescription = spoken },
    )
}

private fun receiptController(context: Context) = LifecycleCameraController(context).apply {
    setEnabledUseCases(CameraController.IMAGE_CAPTURE)
    cameraSelector = CameraSelector.DEFAULT_BACK_CAMERA
    imageCaptureResolutionSelector = ResolutionSelector.Builder()
        .setResolutionStrategy(ResolutionStrategy(LARGEST, ResolutionStrategy.FALLBACK_RULE_CLOSEST_LOWER_THEN_HIGHER))
        .build()
}

/** What the preview showed, or null when the camera gave no picture. */
private suspend fun CameraController.photo(): Bitmap? = suspendCancellableCoroutine { taken ->
    takePicture(
        Dispatchers.Default.asExecutor(),
        object : ImageCapture.OnImageCapturedCallback() {
            override fun onCaptureSuccess(image: ImageProxy) = taken.resume(image.use { it.upright() })

            override fun onError(exception: ImageCaptureException) = taken.resume(null)
        },
    )
}

private fun ImageProxy.upright(): Bitmap {
    val turn = Matrix().apply { postRotate(imageInfo.rotationDegrees.toFloat()) }
    return Bitmap.createBitmap(toBitmap(), cropRect.left, cropRect.top, cropRect.width(), cropRect.height(), turn, true)
}
