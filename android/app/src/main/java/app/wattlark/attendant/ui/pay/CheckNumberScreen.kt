package app.wattlark.attendant.ui.pay

import android.graphics.Bitmap
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.rememberTransformableState
import androidx.compose.foundation.gestures.transformable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.isSpecified
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsPropertyKey
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.center
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.toOffset
import app.wattlark.attendant.R
import app.wattlark.attendant.pay.FoundNumber
import app.wattlark.attendant.pay.ReceiptReader
import app.wattlark.attendant.pay.ReferenceNumber
import app.wattlark.attendant.photos.ReceiptPhoto
import app.wattlark.attendant.photos.smallerPicture
import app.wattlark.attendant.photos.textLines
import app.wattlark.attendant.ui.components.BackBar
import app.wattlark.attendant.ui.components.BusyIndicator
import app.wattlark.attendant.ui.components.NoticeText
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.components.rememberPicture
import app.wattlark.attendant.ui.components.topInset
import app.wattlark.attendant.ui.sale.TakenReceipt
import app.wattlark.attendant.ui.theme.AppColors
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** Of the height on a tall screen; the number stays in view under it. */
private const val PHOTO_HEIGHT = 0.45f
private const val MOST_ENLARGED = 5f

/** How many times larger the photo is shown than it fits, for the tests. */
val Enlarged = SemanticsPropertyKey<Float>("Enlarged")

/** Reads [picture] on the tablet, with or without a connection (015 AS8-7). Back forgets it. */
@Composable
fun ReadingScreen(picture: Bitmap, onRead: (TakenReceipt) -> Unit, onBack: () -> Unit) {
    val read by rememberUpdatedState(onRead)
    LaunchedEffect(picture) { read(withContext(Dispatchers.Default) { receiptOf(picture) }) }
    BackHandler(onBack = onBack)
    Column(
        verticalArrangement = Arrangement.spacedBy(16.dp, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally,
        modifier = Modifier.fillMaxSize().background(AppColors.SaleFoot),
    ) {
        BusyIndicator()
        Text(stringResource(R.string.pay_reading), style = MaterialTheme.typography.titleMedium)
    }
}

private suspend fun receiptOf(picture: Bitmap) =
    TakenReceipt(ReceiptPhoto(smallerPicture(picture)), ReceiptReader.read(textLines(picture)))

/** The attendant holds the number against the customer's screen before it is used (015 FR-031). */
@Composable
fun CheckNumberScreen(receipt: TakenReceipt, model: PayModel, actions: PayActions, onTakeAgain: () -> Unit) {
    BackHandler(onBack = actions.onDropReceipt)
    Column(modifier = Modifier.fillMaxSize().background(AppColors.SaleFoot).topInset()) {
        BackBar(stringResource(R.string.pay_check_number), stringResource(R.string.pay_photo_back), actions.onDropReceipt)
        BoxWithConstraints {
            val wide = maxWidth > maxHeight
            val height = if (wide) maxHeight else maxHeight * PHOTO_HEIGHT
            BesideOrBelow(
                wide = wide,
                first = { EnlargeablePhoto(receipt.photo, height) },
                rest = { NumberToCompare(receipt, model, actions, onTakeAgain) },
                foot = {
                    WideButton(stringResource(R.string.pay_use_number), actions.onUseNumber, FootPadding, enabled = ReferenceNumber.of(model.reference) != null)
                },
            )
        }
    }
}

@Composable
private fun NumberToCompare(receipt: TakenReceipt, model: PayModel, actions: PayActions, onTakeAgain: () -> Unit) {
    val numbers = receipt.read.numbers
    Column(verticalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.padding(vertical = 12.dp)) {
        OtherAmount(model)
        Text(
            stringResource(if (numbers.isEmpty()) R.string.pay_no_number else R.string.pay_compare),
            style = MaterialTheme.typography.titleMedium,
        )
        if (numbers.size > 1) NumberChoice(numbers, receipt.picked, actions.onPick)
        ReferenceField(model, actions, MaterialTheme.typography.headlineMedium)
        OutlinedPill(stringResource(R.string.pay_take_again), onTakeAgain, Modifier.align(Alignment.CenterHorizontally))
    }
}

@Composable
private fun NumberChoice(numbers: List<FoundNumber>, picked: String?, onPick: (String) -> Unit) =
    Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.selectableGroup()) {
        val shape = MaterialTheme.shapes.medium
        val highlight = MaterialTheme.colorScheme.primary
        numbers.forEach { (number, words) ->
            val selected = number == picked
            Column(
                verticalArrangement = Arrangement.Center,
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(min = 56.dp)
                    .clip(shape)
                    .background(AppColors.PaymentOption)
                    .then(if (selected) Modifier.border(2.dp, highlight, shape) else Modifier)
                    .selectable(selected, role = Role.RadioButton) { onPick(number) }
                    .padding(horizontal = 14.dp, vertical = 6.dp),
            ) {
                Text(words, style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText)
                Text(number, style = MaterialTheme.typography.titleMedium, color = if (selected) highlight else AppColors.Text)
            }
        }
    }

/** All of the photo; two fingers enlarge it, and then one moves it. */
@Composable
private fun EnlargeablePhoto(photo: ReceiptPhoto, height: Dp) {
    val picture = rememberPicture(photo.jpeg) ?: return
    var scale by remember(photo) { mutableFloatStateOf(1f) }
    var offset by remember(photo) { mutableStateOf(Offset.Zero) }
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
    Box(modifier = Modifier.fillMaxWidth().height(height).clipToBounds().onSizeChanged { size = it }) {
        Image(
            picture,
            stringResource(R.string.photo_title),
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
