package app.wattlark.attendant.ui.components

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.photos.ServicePhoto
import app.wattlark.attendant.sale.SingleItem
import app.wattlark.attendant.ui.sale.AddOnsTaken
import app.wattlark.attendant.ui.sale.SaleProblem

private val SmallPhoto = 56.dp

/** Of the single items of a line, until more are asked for. */
private const val ROWS_AT_ONCE = 30

/** What the photos on the lines of a sale need. */
class LinePhotos(
    /** Said at its row, which is [neededRow]. */
    val needed: SaleProblem.PhotoNeeded?,
    val neededRow: BringIntoViewRequester,
    val onTake: (SingleItem) -> Unit,
    val onOpen: (ServicePhoto) -> Unit,
    val onRemove: (SingleItem) -> Unit,
)

/** What the single items of a line have on top. */
class LineRowAddOns(val currency: String, val onOpen: (SingleItem) -> Unit)

/** A row for each of [items]. One that is in a package goes only with the package. */
@Composable
fun ItemRows(items: List<SingleItem>, photos: LinePhotos, modifier: Modifier = Modifier, addOns: LineRowAddOns? = null) {
    var shown by rememberSaveable { mutableIntStateOf(ROWS_AT_ONCE) }
    val needed = items.indexOfFirst { it.place == photos.needed?.place }
    val inSight = shown.coerceAtLeast(needed + 1)
    Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = modifier.fillMaxWidth()) {
        items.take(inSight).forEachIndexed { at, item ->
            Column(modifier = if (at == needed) Modifier.bringIntoViewRequester(photos.neededRow) else Modifier) {
                RowOf(item, photos, addOns)
                if (at == needed) ProblemText(stringResource(R.string.sale_photo_needed, item.label))
            }
        }
        if (items.size > inSight) OutlinedPill(stringResource(R.string.show_more), onClick = { shown = inSight + ROWS_AT_ONCE })
    }
}

@Composable
private fun RowOf(item: SingleItem, photos: LinePhotos, addOns: LineRowAddOns?) {
    val without = stringResource(R.string.service_photo_without)
    ItemPhotos(
        ItemRow(item.label, item.number, item.photos.taken.size, item.lacksPhoto, without.takeIf { item.noPhoto != null && item.asksPhoto == Asks.Required }),
        onOpen = { photos.onOpen(item.photos.taken[it]) },
        onTake = { photos.onTake(item) }.takeUnless { item.asksPhoto == Asks.No || item.photos.areAll },
        onRemove = { photos.onRemove(item) }.takeIf { item.number != null && item.place.part == null },
        addOns = addOns?.let { RowAddOns(onOpen = { it.onOpen(item) }) { AddOnsTaken(item.addOns, it.currency) } },
    ) { at, size -> Taken(item.photos.taken[at], size) }
}

/** In the order taken, with a ring around [current]; without [onOpen] they are only shown. */
@Composable
fun SmallPhotos(label: String, taken: List<ServicePhoto>, modifier: Modifier = Modifier, current: ServicePhoto? = null, onOpen: ((ServicePhoto) -> Unit)? = null) {
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp), modifier = modifier) {
        taken.forEachIndexed { at, photo ->
            val ring = if (photo == current) Modifier.border(2.dp, Color.White, MaterialTheme.shapes.small) else Modifier
            val chosen = if (current == null) Modifier else Modifier.semantics { selected = photo == current }
            PhotoPlate(stringResource(R.string.service_photo_spoken, at + 1, taken.size, label), SmallPhoto, ring.then(chosen), onOpen?.let { { it(photo) } }) { Taken(photo, SmallPhoto) }
        }
    }
}

@Composable
private fun Taken(photo: ServicePhoto, size: Dp) {
    rememberPicture(photo.jpeg, atLeast = size).pictureOrNull?.let {
        Image(it, contentDescription = null, contentScale = ContentScale.Crop, modifier = Modifier.fillMaxSize())
    }
}

/** One [photo] of [of] in place of the sale, with the others of that item below; two fingers enlarge it. */
@Composable
fun LargePhoto(photo: ServicePhoto, of: SingleItem, onOpen: (ServicePhoto) -> Unit, onTakeAgain: () -> Unit, onRemove: () -> Unit, onBack: () -> Unit) {
    val at = of.photos.taken.indexOf(photo)
    val count = of.photos.taken.size
    BackHandler(onBack = onBack)
    Column(horizontalAlignment = Alignment.CenterHorizontally, modifier = Modifier.fillMaxSize().background(Color.Black).topInset()) {
        BackBar(of.label, stringResource(R.string.service_photo_back), onBack)
        EnlargeablePhoto(photo.jpeg, stringResource(R.string.service_photo_title, of.label), Modifier.weight(1f))
        if (count > 1) SmallPhotos(of.label, of.photos.taken, Modifier.padding(horizontal = ScreenMargin).padding(top = 12.dp), current = photo, onOpen)
        Text(
            stringResource(R.string.service_photo_at, at + 1, count),
            style = MaterialTheme.typography.bodyMedium,
            textAlign = TextAlign.Center,
            modifier = Modifier.padding(top = 12.dp),
        )
        Row(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            modifier = Modifier.fillMaxWidth().padding(horizontal = ScreenMargin, vertical = 12.dp),
        ) {
            OutlinedPill(stringResource(R.string.pay_take_again), onTakeAgain, Modifier.weight(1f))
            OutlinedPill(stringResource(R.string.sale_remove), onRemove, Modifier.weight(1f))
        }
    }
}
