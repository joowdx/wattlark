package app.wattlark.attendant.ui.sale

import androidx.activity.compose.BackHandler
import androidx.annotation.StringRes
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.components.BigFigure
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.components.headerFade
import app.wattlark.attendant.ui.components.topInset
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.HeaderColors

/** After a sale that makes an order: the number to write on the bag, read from an arm's length (014 AS1-2). */
@Composable
fun OrderNumberScreen(sale: RecordedSale, order: NewOrder, currency: String, onPutIn: () -> Unit, onLeave: () -> Unit) {
    BackHandler(onBack = onLeave)
    Column(modifier = Modifier.fillMaxSize().background(AppColors.Background).headerFade(HeaderColors.Queue).topInset()) {
        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(8.dp, Alignment.CenterVertically),
            modifier = Modifier.weight(1f).fillMaxWidth().verticalScroll(rememberScrollState()).padding(ScreenMargin),
        ) {
            val number = order.number.toString()
            Column(modifier = Modifier.semantics(mergeDescendants = true) { heading() }) {
                Text(
                    stringResource(R.string.order_word),
                    style = MaterialTheme.typography.titleLarge,
                    textAlign = TextAlign.Center,
                    modifier = Modifier.fillMaxWidth(),
                )
                BigFigure(number, MaterialTheme.typography.displayLarge.copy(fontSize = 128.sp, lineHeight = 136.sp, textAlign = TextAlign.Center))
            }
            order.name?.let { Text(it, style = MaterialTheme.typography.headlineLarge, textAlign = TextAlign.Center) }
            order.owedMinor?.let {
                Text(
                    stringResource(R.string.order_not_paid, formatMoney(it, currency)),
                    style = MaterialTheme.typography.titleMedium,
                    color = AppColors.Warning,
                )
            }
            Text(stringResource(R.string.order_write, order.number), style = MaterialTheme.typography.bodyLarge, textAlign = TextAlign.Center)
            Recorded(sale, currency)
        }
        Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(horizontal = ScreenMargin, vertical = 12.dp)) {
            if (order.laundry) {
                WideButton(stringResource(R.string.order_put_in_machine), onPutIn)
                OutlinedPill(stringResource(R.string.order_leave), onLeave, Modifier.fillMaxWidth())
            } else {
                WideButton(stringResource(R.string.order_leave), onLeave)
            }
        }
    }
}

/** What the message on Sell says of a sale without an order. */
@Composable
private fun Recorded(sale: RecordedSale, currency: String) = Column(horizontalAlignment = Alignment.CenterHorizontally) {
    Text(
        if (sale.kept) stringResource(R.string.saved_on_tablet) else stringResource(R.string.sale_recorded, formatMoney(sale.totalMinor, currency)),
        style = MaterialTheme.typography.bodySmall,
        color = AppColors.SecondaryText,
    )
    if (sale.photoLost) Lost(R.string.photo_not_saved)
    if (sale.servicePhotosLost) Lost(R.string.service_photo_tablet_full)
}

@Composable
private fun Lost(@StringRes said: Int) = Text(stringResource(said), style = MaterialTheme.typography.bodySmall, color = AppColors.Warning)
