package app.wattlark.attendant.ui.pay

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.keepScreenOn
import androidx.compose.ui.res.stringResource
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
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.components.topInset
import app.wattlark.attendant.ui.theme.AppColors

/** The code with its white edge (015 research R9): large enough to scan from 30 cm. */
private val PHONE_CODE = 360.dp
private val TABLET_CODE = 440.dp
private val SMALLEST_CODE = 320.dp
private val TABLET = 600.dp

/** Of the height on a wide screen; the texts of the card have the rest. */
private const val CODE_HEIGHT = 0.7f

/** What the payment screen needs; the view model owns all of it. */
data class PayModel(
    val shopName: String,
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
)

class PayActions(
    val onBack: () -> Unit,
    val onCodeNotAccepted: () -> Unit,
    val onReference: (String) -> Unit,
    val onRecord: () -> Unit,
)

/** Shown to the customer to pay by one method, then the attendant records the money (015 US2). */
@Composable
fun PayScreen(model: PayModel, actions: PayActions) {
    BackHandler(onBack = actions.onBack)
    Column(modifier = Modifier.fillMaxSize().background(AppColors.SaleFoot).topInset().keepScreenOn()) {
        BackBar(stringResource(R.string.pay_with, model.method.name), model.back, actions.onBack)
        BoxWithConstraints {
            if (maxWidth > maxHeight) Beside(model, actions, maxHeight) else Below(model, actions, maxWidth)
        }
    }
}

/** The card on top and the rest under it; only Record stays in place. */
@Composable
private fun Below(model: PayModel, actions: PayActions, width: Dp) {
    val side = minOf(width - ScreenMargin * 2, if (width >= TABLET) TABLET_CODE else PHONE_CODE)
    Column(modifier = Modifier.fillMaxSize()) {
        Column(modifier = Modifier.weight(1f).verticalScroll(rememberScrollState()).padding(horizontal = ScreenMargin)) {
            Card(model, side)
            Rest(model, actions)
        }
        Record(model, actions)
    }
}

/** On a wide screen: the card left, the rest right. */
@Composable
private fun Beside(model: PayModel, actions: PayActions, height: Dp) {
    val side = (height * CODE_HEIGHT).coerceIn(minOf(height, SMALLEST_CODE), TABLET_CODE)
    Row(modifier = Modifier.fillMaxSize()) {
        Column(modifier = Modifier.weight(1f).verticalScroll(rememberScrollState()).padding(horizontal = ScreenMargin)) { Card(model, side) }
        Column(modifier = Modifier.weight(1f)) {
            Column(modifier = Modifier.weight(1f).verticalScroll(rememberScrollState()).padding(horizontal = ScreenMargin)) { Rest(model, actions) }
            Record(model, actions)
        }
    }
}

@Composable
private fun Card(model: PayModel, codeSide: Dp) = PaymentCard(model.shopName, model.method, model.code, model.amount, codeSide)

@Composable
private fun Rest(model: PayModel, actions: PayActions) {
    Column(verticalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.padding(vertical = 12.dp)) {
        (model.code as? ShownCode.Ready)?.let { code ->
            if (code.customerTypes) {
                Text(stringResource(R.string.pay_customer_types, model.amount), style = MaterialTheme.typography.titleMedium)
            } else {
                OutlinedPill(stringResource(R.string.pay_code_refused), actions.onCodeNotAccepted, Modifier.align(Alignment.CenterHorizontally), enabled = !model.busy)
            }
        }
        if (model.method.asksReference) {
            FormField(
                value = model.reference,
                onValueChange = actions.onReference,
                label = stringResource(R.string.pay_reference),
                enabled = !model.busy,
                keyboardOptions = KeyboardOptions(KeyboardCapitalization.Characters, autoCorrectEnabled = false, KeyboardType.Ascii, ImeAction.Done),
            )
        }
        model.problem?.let { ProblemText(it) }
    }
}

@Composable
private fun Record(model: PayModel, actions: PayActions) {
    WideButton(
        model.record,
        actions.onRecord,
        Modifier.padding(horizontal = ScreenMargin).padding(top = 8.dp, bottom = 12.dp),
        enabled = model.canRecord,
        busy = model.busy,
    )
}
