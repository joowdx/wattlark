package app.wattlark.attendant.ui.pay

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.PaymentMethod
import app.wattlark.attendant.pay.ShownCode
import app.wattlark.attendant.ui.components.BigFigure

private val Ink = Color(0xFF04210F)
private val SecondaryInk = Color(0xFF3F5A48)

/** What the customer looks at: who is paid, the code and the amount; dark on white in every theme. */
@Composable
fun PaymentCard(shopName: String, method: PaymentMethod, code: ShownCode?, amount: String, codeSide: Dp, modifier: Modifier = Modifier) {
    val account = method.code.takeIf { code is ShownCode.Ready }
    val spoken = account?.let { listOfNotNull(stringResource(R.string.pay_code_spoken, amount), method.name, it.accountName).joinToString() }
    val type = MaterialTheme.typography
    Column(
        horizontalAlignment = Alignment.CenterHorizontally,
        modifier = modifier
            .fillMaxWidth()
            .background(Color.White, MaterialTheme.shapes.medium)
            .padding(vertical = 14.dp)
            .semantics(mergeDescendants = true) { spoken?.let { contentDescription = it } },
    ) {
        CardText(shopName, type.bodySmall, SecondaryInk)
        CardText(method.name, type.titleLarge)
        when (code) {
            // No padding: the white around the code is part of its picture.
            is ShownCode.Ready -> PaymentCode(code.content, Modifier.size(codeSide))
            ShownCode.Broken -> CardText(stringResource(R.string.pay_code_broken), type.bodyLarge, modifier = Modifier.padding(vertical = 24.dp))
            null -> Unit
        }
        account?.accountName?.let { CardText(it, type.titleMedium) }
        account?.fullName?.let { CardText(it, type.bodySmall, SecondaryInk) }
        BigFigure(amount, type.displaySmall.copy(textAlign = TextAlign.Center), Modifier.padding(horizontal = 14.dp).padding(top = 6.dp), Ink)
    }
}

@Composable
private fun CardText(text: String, style: TextStyle, color: Color = Ink, modifier: Modifier = Modifier) {
    Text(text, style = style, color = color, textAlign = TextAlign.Center, modifier = modifier.padding(horizontal = 14.dp))
}
