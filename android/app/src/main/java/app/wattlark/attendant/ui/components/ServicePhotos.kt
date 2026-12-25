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
import app.wattlark.attendant.photos.ServicePhoto
import app.wattlark.attendant.sale.SingleItem
import app.wattlark.attendant.ui.sale.SaleProblem

private val SmallPhoto = 56.dp

/** What the photos on the lines of a sale need. */
class LinePhotos(
    /** Said at its row, which is [neededRow]. */
    val needed: SaleProblem.PhotoNeeded?,
    val neededRow: BringIntoViewRequester,
    val onTake: (SingleItem) -> Unit,
    val onOpen: (ServicePhoto) -> Unit,
    val onRemove: (SingleItem) -> Unit,
)

/** A row for each of [items]. One that is in a package goes only with the package. */
@Composable
fun PhotoRows(items: List<SingleItem>, photos: LinePhotos, modifier: Modifier = Modifier) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = modifier.fillMaxWidth()) {
        items.forEach { item ->
            val isNeeded = photos.needed?.place == item.place
            Column(modifier = if (isNeeded) Modifier.bringIntoViewRequester(photos.neededRow) else Modifier) {
                ItemPhotos(
                    ItemRow(item.label, item.number, item.photos.taken.size, item.lacksPhoto, item.noPhoto?.let { stringResource(R.string.service_photo_without) }),
                    onOpen = { photos.onOpen(item.photos.taken[it]) },
                    onTake = { photos.onTake(item) }.takeUnless { item.photos.areAll },
                    onRemove = { photos.onRemove(item) }.takeIf { item.number != null && item.place.part == null },
                ) { at, size -> Taken(item.photos.taken[at], size) }
                if (isNeeded) ProblemText(stringResource(R.string.sale_photo_needed, item.label))
            }
        }
    }
}

/** In the order taken, with a ring around [current]; without [onOpen] they are only shown. */
@Composable
fun SmallPhotos(of: SingleItem, modifier: Modifier = Modifier, current: ServicePhoto? = null, onOpen: ((ServicePhoto) -> Unit)? = null) {
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp), modifier = modifier) {
        of.photos.taken.forEachIndexed { at, photo ->
            val ring = if (photo == current) Modifier.border(2.dp, Color.White, MaterialTheme.shapes.small) else Modifier
            val chosen = if (current == null) Modifier else Modifier.semantics { selected = photo == current }
            PhotoPlate(spokenPhoto(at, of), SmallPhoto, ring.then(chosen), onOpen?.let { { it(photo) } }) { Taken(photo, SmallPhoto) }
        }
    }
}

@Composable
private fun Taken(photo: ServicePhoto, size: Dp) {
    rememberPicture(photo.jpeg, atLeast = size).pictureOrNull?.let {
        Image(it, contentDescription = null, contentScale = ContentScale.Crop, modifier = Modifier.fillMaxSize())
    }
}

@Composable
private fun spokenPhoto(at: Int, of: SingleItem) = stringResource(R.string.service_photo_spoken, at + 1, of.photos.taken.size, of.label)

/** One [photo] of [of] in place of the sale, with the others of that item below; two fingers enlarge it. */
@Composable
fun LargePhoto(photo: ServicePhoto, of: SingleItem, onOpen: (ServicePhoto) -> Unit, onTakeAgain: () -> Unit, onRemove: () -> Unit, onBack: () -> Unit) {
    val at = of.photos.taken.indexOf(photo)
    val count = of.photos.taken.size
    BackHandler(onBack = onBack)
    Column(horizontalAlignment = Alignment.CenterHorizontally, modifier = Modifier.fillMaxSize().background(Color.Black).topInset()) {
        BackBar(of.label, stringResource(R.string.service_photo_back), onBack)
        EnlargeablePhoto(photo.jpeg, stringResource(R.string.service_photo_title, of.label), Modifier.weight(1f))
        if (count > 1) SmallPhotos(of, Modifier.padding(horizontal = ScreenMargin).padding(top = 12.dp), current = photo, onOpen)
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
