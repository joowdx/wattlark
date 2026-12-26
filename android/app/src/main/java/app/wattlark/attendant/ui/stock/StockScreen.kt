package app.wattlark.attendant.ui.stock

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.R
import app.wattlark.attendant.api.Sold
import app.wattlark.attendant.api.StockEntryType
import app.wattlark.attendant.api.StockItem
import app.wattlark.attendant.records.amountText
import app.wattlark.attendant.records.packsText
import app.wattlark.attendant.ui.components.Account
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.PillButton
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.ScreenHeader
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.Skeleton
import app.wattlark.attendant.ui.components.StatusBanner
import app.wattlark.attendant.ui.components.formatShopTime
import app.wattlark.attendant.ui.components.headerFade
import app.wattlark.attendant.ui.components.largeFont
import app.wattlark.attendant.ui.components.spokenStock
import app.wattlark.attendant.ui.components.stockFlag
import app.wattlark.attendant.ui.components.topInset
import app.wattlark.attendant.ui.components.unitsOf
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.HeaderColors

/** The Stock tab: each product's units on hand; a row opens stock in, write-off and count (US4, US5). */
@Composable
fun StockScreen(viewModel: StockViewModel, timeZone: String, account: Account, list: LazyListState) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val snackbar = remember { SnackbarHostState() }
    var menuFor by rememberSaveable { mutableStateOf<String?>(null) }
    SavedSnackbar(state.saved, snackbar, viewModel::dismissSaved)

    Box(modifier = Modifier.fillMaxSize()) {
        LazyColumn(state = list, contentPadding = PaddingValues(bottom = ScreenMargin), modifier = Modifier.fillMaxSize()) {
            item { Head(state, viewModel, account) }
            state.items.orEmpty().grouped().forEach { group ->
                if (group.family != null) {
                    item(key = "family ${group.family.id}") { FamilyHead(group, state, Modifier.padding(horizontal = ScreenMargin).padding(top = 6.dp)) }
                }
                items(group.items, key = { it.id }) { item -> StockRow(item, state, timeZone, onOpen = { menuFor = item.id }) }
            }
        }
        SnackbarHost(snackbar, modifier = Modifier.align(Alignment.BottomCenter))
    }
    state.items?.find { it.id == menuFor }?.let { item ->
        StockItemSheet(
            item,
            state,
            onAction = {
                menuFor = null
                viewModel.open(it)
            },
            onDismiss = { menuFor = null },
        )
    }
    val draft = state.draft?.takeIf { state.open } ?: return
    when (val sheet = draft.sheet) {
        is StockSheet.StockIn -> StockInSheet(sheet, draft, state, viewModel)
        is StockSheet.WriteOff -> WriteOffSheet(sheet, draft, state, viewModel)
        is StockSheet.Count -> Unit
    }
}

@Composable
private fun Head(state: StockScreenState, viewModel: StockViewModel, account: Account) {
    Column(
        verticalArrangement = Arrangement.spacedBy(12.dp),
        modifier = Modifier.fillMaxWidth().headerFade(HeaderColors.Stock).topInset().padding(horizontal = ScreenMargin).padding(bottom = 10.dp),
    ) {
        ScreenHeader(stringResource(R.string.stock_title), account = account)
        state.banner?.let { StatusBanner(it) }
        when {
            state.loading -> Skeleton(48, 52, 52, 52)
            state.items == null -> {
                if (state.banner == null) state.problem?.let { ProblemText(stockProblemText(it)) }
                OutlinedPill(stringResource(R.string.try_again), viewModel::load)
            }
            state.items.isEmpty() -> Text(stringResource(R.string.stock_empty), style = MaterialTheme.typography.bodyLarge)
            else -> PillButton(stringResource(R.string.count_shelf), { viewModel.open(StockSheet.Count(focus = null)) })
        }
    }
}

/** One control: picture and name, or the values of a variant, the flag and the last count, and the units on hand, in packs too. */
@Composable
private fun StockRow(item: StockItem, state: StockScreenState, timeZone: String, onOpen: () -> Unit) {
    val ownUnits = state.unitsAreOwn
    val counted = item.lastCountMs?.let { stringResource(R.string.stock_last_count, formatShopTime(it, timeZone, withDate = true)) }
        ?: stringResource(R.string.stock_never_counted)
    val packs = packsText(item.onHand, item.unit, item.pack)
    val notSold = stringResource(R.string.stock_not_sold).takeIf { item.sold == Sold.NotSold }
    val spoken = listOfNotNull(
        item.name,
        notSold,
        spokenStock(item.onHand, item.unit, item.low, item.belowZero, ownUnits),
        packs,
        if (item.belowZero) stringResource(R.string.stock_below_zero) else counted,
    ).joinToString(", ")
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        modifier = Modifier
            .fillMaxWidth()
            .clickable(role = Role.Button, onClick = onOpen)
            .semantics { contentDescription = spoken }
            .heightIn(min = 64.dp)
            .padding(horizontal = ScreenMargin, vertical = 6.dp)
            .padding(start = item.indent),
    ) {
        if (!largeFont() && item.family == null) StockPicture(item, state.pictures, Modifier.size(52.dp))
        Column(modifier = Modifier.weight(1f).clearAndSetSemantics {}) {
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), itemVerticalAlignment = Alignment.CenterVertically) {
                Text(item.label, style = MaterialTheme.typography.titleSmall)
                notSold?.let { Mark(it) }
            }
            Text(facts(item, counted), style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText)
        }
        Column(horizontalAlignment = Alignment.End, modifier = Modifier.clearAndSetSemantics {}) {
            Text(
                amountText(item.onHand, null),
                style = MaterialTheme.typography.headlineSmall,
                color = if (item.belowZero) AppColors.Problem else Color.Unspecified,
            )
            Text(unitsOf(item.unit, ownUnits), style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText)
            packs?.let { Text(it, style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText) }
        }
        Icon(painterResource(R.drawable.ic_dots), contentDescription = null, tint = AppColors.SecondaryText)
    }
}

@Composable
private fun Mark(text: String) = Text(
    text,
    fontSize = 13.sp,
    fontWeight = FontWeight.SemiBold,
    modifier = Modifier.background(AppColors.Control, CircleShape).padding(horizontal = 9.dp, vertical = 1.dp),
)

/** "Low · Not counted yet", the flag in its colour, or what to do about units below zero. */
@Composable
private fun facts(item: StockItem, counted: String) = buildAnnotatedString {
    if (item.belowZero) {
        withStyle(SpanStyle(color = AppColors.Problem, fontWeight = FontWeight.SemiBold)) { append(stringResource(R.string.stock_below_zero)) }
        return@buildAnnotatedString
    }
    stockFlag(item.low, item.belowZero)?.let { flag ->
        withStyle(SpanStyle(color = flag.color, fontWeight = FontWeight.SemiBold)) { append(stringResource(flag.label)) }
        append(" · ")
    }
    append(counted)
}

@Composable
private fun SavedSnackbar(saved: SavedStock?, snackbar: SnackbarHostState, onShown: () -> Unit) {
    val text = saved?.let {
        stringResource(
            when (it.type.takeUnless { _ -> it.kept }) {
                null -> R.string.saved_on_tablet
                StockEntryType.StockIn -> R.string.stock_in_saved
                StockEntryType.WriteOff -> R.string.write_off_saved
                StockEntryType.Count -> R.string.count_saved
            },
        )
    }
    LaunchedEffect(saved) {
        text ?: return@LaunchedEffect
        snackbar.showSnackbar(text, duration = SnackbarDuration.Short)
        onShown()
    }
}
