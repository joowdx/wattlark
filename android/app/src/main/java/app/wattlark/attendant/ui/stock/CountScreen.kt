package app.wattlark.attendant.ui.stock

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.StockItem
import app.wattlark.attendant.ui.components.BackBar
import app.wattlark.attendant.ui.components.FormField
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.components.headerFade
import app.wattlark.attendant.ui.components.largeFont
import app.wattlark.attendant.ui.components.topInset
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.HeaderColors
import app.wattlark.attendant.ui.theme.PriceListPictures

/**
 * A shelf count, full screen: units counted per product, sent as one submission (AS5-2, AS5-4).
 * Products left blank are not counted; the server works out the variance.
 */
@Composable
fun CountScreen(state: StockScreenState, viewModel: StockViewModel) {
    val draft = state.draft ?: return
    val focus = (draft.sheet as? StockSheet.Count)?.focus
    BackHandler(onBack = viewModel::close)
    Column(modifier = Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background).headerFade(HeaderColors.Stock).topInset()) {
        BackBar(stringResource(R.string.count_title), stringResource(R.string.count_back), viewModel::close)
        Column(
            verticalArrangement = Arrangement.spacedBy(16.dp),
            modifier = Modifier.weight(1f).verticalScroll(rememberScrollState()).padding(ScreenMargin),
        ) {
            Text(stringResource(R.string.count_hint), style = MaterialTheme.typography.bodyLarge)
            state.items.orEmpty().grouped(first = focus).forEach { group ->
                FamilyHead(group, state)
                group.items.forEach { item ->
                    CountRow(item, state.pictures, draft.counts[item.id].orEmpty(), enabled = !state.busy) { viewModel.countChanged(item.id, it) }
                }
            }
        }
        Column(
            verticalArrangement = Arrangement.spacedBy(12.dp),
            modifier = Modifier.padding(horizontal = ScreenMargin).padding(top = 8.dp, bottom = 12.dp),
        ) {
            state.problem?.let { ProblemText(stockProblemText(it)) }
            WideButton(stringResource(R.string.count_submit), viewModel::submit, enabled = draft.ready, busy = state.busy)
        }
    }
}

/** The field goes under the name from 150 % font size. */
@Composable
private fun CountRow(item: StockItem, pictures: PriceListPictures, counted: String, enabled: Boolean, onCounted: (String) -> Unit) {
    val field = @Composable {
        FormField(
            value = counted,
            onValueChange = onCounted,
            label = null,
            spoken = stringResource(R.string.count_counted, item.name, item.unit),
            enabled = enabled,
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
            textStyle = MaterialTheme.typography.titleMedium,
        )
    }
    if (largeFont()) {
        Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(start = item.indent)) {
            NameAndUnit(item)
            field()
        }
    } else {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            modifier = Modifier.padding(start = item.indent),
        ) {
            if (item.family == null) StockPicture(item, pictures, Modifier.size(52.dp))
            NameAndUnit(item, Modifier.weight(1f))
            Box(modifier = Modifier.width(112.dp)) { field() }
        }
    }
}

@Composable
private fun NameAndUnit(item: StockItem, modifier: Modifier = Modifier) {
    Column(modifier = modifier) {
        Text(item.label, style = MaterialTheme.typography.titleSmall)
        Text(item.unit, style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText)
    }
}
