package app.wattlark.attendant.ui.pay

import android.graphics.Bitmap
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.BoxWithConstraintsScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.exclude
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.keepScreenOn
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.PaymentMethod
import app.wattlark.attendant.pay.ShownCode
import app.wattlark.attendant.ui.components.BackBar
import app.wattlark.attendant.ui.components.FormField
import app.wattlark.attendant.ui.components.NoticeText
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.ShopPicture
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.components.rememberPicture
import app.wattlark.attendant.ui.components.topInset
import app.wattlark.attendant.ui.sale.TakenReceipt
import app.wattlark.attendant.ui.theme.AppColors
import kotlinx.coroutines.delay

/** The code with its white edge (015 research R9): large enough to scan from 30 cm. */
private val PHONE_CODE = 360.dp
private val TABLET_CODE = 440.dp
private val SMALLEST_CODE = 320.dp
private val TABLET = 600.dp

/** Of the height on a wide screen; the texts of the card have the rest. */
private const val CODE_HEIGHT = 0.7f
private const val SECOND_TAP_MS = 500L

/** What the payment screen needs; the view model owns all of it. */
data class PayModel(
    val shopName: String,
    /** Null without one. */
    val icon: ShopPicture?,
    val method: PaymentMethod,
    val code: ShownCode?,
    val amount: String,
    /** What the way back is to, and what the button does. */
    val back: String,
    val record: String,
    val reference: String,
    val busy: Boolean,
    val canRecord: Boolean,
    val problem: String?,
    val receipt: TakenReceipt?,
    /** What was read from the receipt beside its number, and in words what of it does not fit. */
    val facts: List<ReceiptFact> = emptyList(),
    val doubts: List<String> = emptyList(),
    /** What the owner changed in the packages of the sale, under [problem]. */
    val changes: List<String> = emptyList(),
)

class PayActions(
    val onBack: () -> Unit,
    val onCodeNotAccepted: () -> Unit,
    val onReference: (String) -> Unit,
    val onRecord: () -> Unit,
    val onReceipt: (TakenReceipt) -> Unit,
    val onPick: (String) -> Unit,
    val onUseNumber: () -> Unit,
    val onDropReceipt: () -> Unit,
)

/** Shown to the customer to pay by one method, then the attendant records the money (015 US2); on the way the receipt may be photographed (US8). */
@Composable
fun PayScreen(model: PayModel, actions: PayActions, camera: TakePhoto) {
    var photographing by rememberSaveable { mutableStateOf(false) }
    var cameraRefused by rememberSaveable { mutableStateOf(false) }
    var picture by remember { mutableStateOf<Bitmap?>(null) }
    val takePhoto = {
        cameraRefused = false
        photographing = true
    }
    val leaveCamera = {
        photographing = false
        picture = null
    }
    val taken = picture
    val receipt = model.receipt
    Box(modifier = Modifier.fillMaxSize().keepScreenOn()) {
        when {
            taken != null -> ReadingScreen(
                taken,
                onRead = {
                    actions.onReceipt(it)
                    leaveCamera()
                },
                onBack = leaveCamera,
            )
            photographing -> camera(
                { picture = it },
                {
                    cameraRefused = true
                    leaveCamera()
                },
                leaveCamera,
            )
            receipt?.isCompared == false -> CheckNumberScreen(receipt, model, actions, takePhoto)
            else -> Payment(model, actions, cameraRefused, takePhoto)
        }
    }
}

@Composable
private fun Payment(model: PayModel, actions: PayActions, cameraRefused: Boolean, onTakePhoto: () -> Unit) {
    // The button is where "Use this number" was: the second tap of two must not record.
    var settled by remember { mutableStateOf(model.receipt == null) }
    LaunchedEffect(Unit) {
        delay(SECOND_TAP_MS)
        settled = true
    }
    BackHandler(onBack = actions.onBack)
    Column(modifier = Modifier.fillMaxSize().background(AppColors.SaleFoot).topInset()) {
        BackBar(stringResource(R.string.pay_with, model.method.name), model.back, actions.onBack)
        BoxWithConstraints {
            val wide = isWide()
            val side = if (wide) {
                (maxHeight * CODE_HEIGHT).coerceIn(minOf(maxHeight, SMALLEST_CODE), TABLET_CODE)
            } else {
                minOf(maxWidth - ScreenMargin * 2, if (maxWidth >= TABLET) TABLET_CODE else PHONE_CODE)
            }
            BesideOrBelow(
                wide = wide,
                first = { room -> Card(model, side, room) },
                rest = { Rest(model, actions, cameraRefused, onTakePhoto) },
                foot = { WideButton(model.record, actions.onRecord, FootPadding, enabled = model.canRecord && settled, busy = model.busy) },
            )
        }
    }
}

internal val FootPadding = Modifier.padding(horizontal = ScreenMargin).padding(top = 8.dp, bottom = 12.dp)

/** Without the keyboard, which would make a short screen wide: its field would be made anew and close the keyboard. */
@Composable
internal fun BoxWithConstraintsScope.isWide(): Boolean {
    val keyboard = WindowInsets.ime.exclude(WindowInsets.navigationBars).asPaddingValues().calculateBottomPadding()
    return maxWidth > maxHeight + keyboard
}

/** On a [wide] screen [first] left and the rest right, else one under the other; only [foot] stays in place. [first] is told the height that is seen at once. */
@Composable
internal fun BesideOrBelow(wide: Boolean, first: @Composable (room: Dp) -> Unit, rest: @Composable () -> Unit, foot: @Composable () -> Unit) {
    if (wide) {
        Row(modifier = Modifier.fillMaxSize()) {
            Scrolling(Modifier.weight(1f)) { room -> first(room) }
            Column(modifier = Modifier.weight(1f)) {
                Scrolling(Modifier.weight(1f)) { rest() }
                foot()
            }
        }
    } else {
        Column(modifier = Modifier.fillMaxSize()) {
            Scrolling(Modifier.weight(1f)) { room ->
                first(room)
                rest()
            }
            foot()
        }
    }
}

@Composable
private fun Scrolling(modifier: Modifier, content: @Composable (room: Dp) -> Unit) = BoxWithConstraints(modifier = modifier) {
    val room = maxHeight
    Column(modifier = Modifier.verticalScroll(rememberScrollState()).padding(horizontal = ScreenMargin)) { content(room) }
}


@Composable
private fun Card(model: PayModel, codeSide: Dp, room: Dp) = PaymentCard(model.shopName, model.icon, model.method, model.code, model.amount, codeSide, room)

@Composable
private fun Rest(model: PayModel, actions: PayActions, cameraRefused: Boolean, onTakePhoto: () -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.padding(vertical = 12.dp)) {
        if ((model.code as? ShownCode.Ready)?.customerTypes == true) {
            Text(stringResource(R.string.pay_customer_types, model.amount), style = MaterialTheme.typography.titleMedium)
        }
        if (model.method.asksReference) {
            Doubts(model)
            val picture = model.receipt?.let { rememberPicture(it.photo.jpeg).pictureOrNull }
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.Bottom) {
                Box(modifier = Modifier.weight(1f)) { ReferenceField(model, actions) }
                picture?.let {
                    Image(it, stringResource(R.string.photo_title), Modifier.size(54.dp).clip(MaterialTheme.shapes.small), contentScale = ContentScale.Crop)
                }
            }
            Problem(model)
            val takePhoto = stringResource(if (model.receipt == null) R.string.pay_take_photo else R.string.pay_take_again)
            OutlinedPill(takePhoto, onTakePhoto, Modifier.align(Alignment.CenterHorizontally), enabled = !model.busy)
            if (cameraRefused) NoticeText(stringResource(R.string.pay_type_instead))
        } else {
            Problem(model)
        }
    }
}

@Composable
private fun Problem(model: PayModel) {
    model.problem?.let { ProblemText(it) }
    model.changes.forEach { Text(it, style = MaterialTheme.typography.bodyMedium, color = AppColors.Warning) }
}

/** On one line while it fits; a long number in large text goes on in the next. */
@Composable
internal fun ReferenceField(model: PayModel, actions: PayActions, textStyle: TextStyle = MaterialTheme.typography.bodyLarge) = FormField(
    value = model.reference,
    onValueChange = { actions.onReference(it.filterNot { char -> char == '\n' }) },
    label = stringResource(R.string.pay_reference),
    enabled = !model.busy,
    singleLine = false,
    keyboardOptions = KeyboardOptions(KeyboardCapitalization.Characters, autoCorrectEnabled = false, KeyboardType.Ascii, ImeAction.Done),
    textStyle = textStyle,
)

/** The attendant decides: it may be another sale's receipt, or one for more than one sale (015 AS8-5, 026 AS6-6). */
@Composable
internal fun Doubts(model: PayModel) = model.doubts.forEach { NoticeText(it) }
