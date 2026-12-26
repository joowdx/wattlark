package app.wattlark.attendant.ui.pay

import android.graphics.Bitmap
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.camera.CameraAllowed
import app.wattlark.attendant.ui.camera.Viewfinder
import app.wattlark.attendant.ui.components.BackBar
import app.wattlark.attendant.ui.components.topInset

/** Takes one photo, says that the tablet's camera cannot be used, or goes back without one. */
typealias TakePhoto = @Composable (onTaken: (Bitmap) -> Unit, onRefused: () -> Unit, onBack: () -> Unit) -> Unit

/** The back camera in full screen for one photo of a receipt. */
@Composable
fun ReceiptCamera(onTaken: (Bitmap) -> Unit, onRefused: () -> Unit, onBack: () -> Unit) {
    BackHandler(onBack = onBack)
    Column(modifier = Modifier.fillMaxSize().background(Color.Black).topInset()) {
        BackBar(stringResource(R.string.pay_photograph), stringResource(R.string.pay_photo_back), onBack)
        CameraAllowed(onRefused) { Viewfinder(onTaken, onRefused) }
    }
}
