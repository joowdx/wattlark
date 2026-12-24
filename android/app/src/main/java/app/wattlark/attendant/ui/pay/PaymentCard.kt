package app.wattlark.attendant.ui.pay

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.CodeKind
import app.wattlark.attendant.api.PaymentMethod
import app.wattlark.attendant.pay.ShownCode
import app.wattlark.attendant.ui.components.BigFigure

/** The name of the card for the tests. */
const val PAYMENT_CARD = "payment card"

private val Ink = Color(0xFF04210F)
private val SecondaryInk = Color(0xFF3F5A48)
private val Tag = Color(0xFF4ADE80)

/** What the customer looks at: who is paid, the code or the number, and the amount; dark on white in every theme. */
@Composable
fun PaymentCard(shopName: String, method: PaymentMethod, code: ShownCode?, amount: String, codeSide: Dp, modifier: Modifier = Modifier) {
    val account = method.code.takeIf { code is ShownCode.Ready }
    val spoken = account?.let { listOfNotNull(stringResource(R.string.pay_code_spoken, amount), method.name, stringResource(it.kind.label), it.accountName).joinToString() }
        ?: method.number?.let { stringResource(R.string.pay_number_spoken, amount, method.name, it) }
    val type = MaterialTheme.typography
    Column(
        horizontalAlignment = Alignment.CenterHorizontally,
        modifier = modifier
            .fillMaxWidth()
            .background(Color.White, MaterialTheme.shapes.medium)
            .padding(vertical = 14.dp)
            .testTag(PAYMENT_CARD)
            .semantics(mergeDescendants = true) { spoken?.let { contentDescription = it } },
    ) {
        CardText(shopName, type.bodySmall, SecondaryInk)
        CardText(method.name, type.titleLarge)
        account?.let { KindTag(it.kind) }
        when (code) {
            // No padding: the white around the code is part of its picture.
            is ShownCode.Ready -> PaymentCode(code.content, Modifier.size(codeSide))
            ShownCode.Broken -> CardText(stringResource(R.string.pay_code_broken), type.bodyLarge, modifier = Modifier.padding(vertical = 24.dp))
            null -> Unit
        }
        account?.accountName?.let { CardText(it, type.titleMedium) }
        account?.fullName?.let { CardText(it, type.bodySmall, SecondaryInk) }
        method.number?.let { CardText(it.breakingAtHyphens(), type.displaySmall, modifier = Modifier.padding(top = 6.dp)) }
        BigFigure(amount, type.displaySmall.copy(textAlign = TextAlign.Center), Modifier.padding(horizontal = 14.dp).padding(top = 6.dp), Ink)
    }
}

/** The same text, that may also go on in the next line after a hyphen; between digits it would not. */
private fun String.breakingAtHyphens() = replace("-", "-\u200B")

/** What the customer's app calls a code of this kind. */
private val CodeKind.label
    get() = when (this) {
        CodeKind.Personal -> R.string.pay_code_personal
        CodeKind.Business -> R.string.pay_code_business
    }

@Composable
private fun KindTag(kind: CodeKind) = Text(
    stringResource(kind.label),
    style = MaterialTheme.typography.labelMedium,
    color = Ink,
    modifier = Modifier.padding(top = 4.dp).background(Tag, CircleShape).padding(horizontal = 10.dp, vertical = 3.dp),
)

@Composable
private fun CardText(text: String, style: TextStyle, color: Color = Ink, modifier: Modifier = Modifier) {
    Text(text, style = style, color = color, textAlign = TextAlign.Center, modifier = modifier.padding(horizontal = 14.dp))
}
