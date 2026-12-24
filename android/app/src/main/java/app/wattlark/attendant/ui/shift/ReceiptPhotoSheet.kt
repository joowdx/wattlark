package app.wattlark.attendant.ui.shift

import android.graphics.BitmapFactory
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.stringResource
import app.wattlark.attendant.R
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.ui.components.AppSheet
import app.wattlark.attendant.ui.components.BusyIndicator
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.SheetHead

/** The photo of one receipt, as wide as the sheet so that its text can be read (015 AS8-9). */
@Composable
fun ReceiptPhotoSheet(sheet: ShiftSheet.Photo, shop: Shop, onDismiss: () -> Unit) {
    val facts = when (val of = sheet.of) {
        is PhotoOf.ASale -> listOfNotNull(saleFacts(of.sale, shop), of.sale.reference)
        is PhotoOf.APayment -> listOfNotNull(paymentFacts(of.payment, shop), of.payment.reference)
    }.joinToString(" · ")
    AppSheet(onDismiss) {
        SheetHead(stringResource(R.string.photo_title), facts)
        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            modifier = Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(horizontal = ScreenMargin),
        ) {
            when (val picture = sheet.picture) {
                ReceiptPicture.Loading -> BusyIndicator()
                is ReceiptPicture.Here -> ReceiptImage(picture.jpeg)
                ReceiptPicture.Offline -> Notice(stringResource(R.string.photo_offline))
                ReceiptPicture.NotHere -> Notice(stringResource(R.string.photo_not_here))
            }
        }
    }
}

@Composable
private fun ReceiptImage(jpeg: ByteArray) {
    val image = remember(jpeg) { BitmapFactory.decodeByteArray(jpeg, 0, jpeg.size)?.asImageBitmap() }
    if (image == null) {
        Notice(stringResource(R.string.photo_not_here))
    } else {
        Image(image, stringResource(R.string.photo_title), contentScale = ContentScale.FillWidth, modifier = Modifier.fillMaxWidth())
    }
}

@Composable
private fun Notice(text: String) = Text(text, style = MaterialTheme.typography.bodyLarge, modifier = Modifier.fillMaxWidth())
