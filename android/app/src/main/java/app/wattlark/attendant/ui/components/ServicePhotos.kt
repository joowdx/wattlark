package app.wattlark.attendant.ui.components

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.photos.ServicePhoto
import app.wattlark.attendant.sale.AskingItem
import app.wattlark.attendant.sale.DraftLine
import app.wattlark.attendant.sale.askingItems
import app.wattlark.attendant.ui.sale.SaleProblem
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.PillShape

private val SmallPhoto = 56.dp

/** What the photos on the lines of a sale need. */
class LinePhotos(
    /** Said at its item. */
    val needed: SaleProblem.PhotoNeeded?,
    val hasRoom: Boolean,
    val onTake: (AskingItem) -> Unit,
    val onOpen: (ServicePhoto) -> Unit,
)

/** The photos of each item of [line] that asks for them; in a package each under its name. */
@Composable
fun PhotosOfLine(line: DraftLine, photos: LinePhotos) {
    val items = line.askingItems.filter { it.asksPhoto }
    if (items.isEmpty()) return
    val start = if (largeFont()) ScreenMargin else ScreenMargin + 64.dp
    Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth().padding(start = start, end = ScreenMargin, bottom = 10.dp)) {
        items.forEach { item ->
            if (item.place.part != null) Text(item.item.name, style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryOnColor)
            PhotosOfItem(item, photos)
            if (photos.needed?.place == item.place) ProblemText(stringResource(R.string.sale_photo_needed, item.item.name))
        }
    }
}

@Composable
private fun PhotosOfItem(item: AskingItem, photos: LinePhotos) {
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp), itemVerticalAlignment = Alignment.CenterVertically) {
        SmallPhotos(item, photos.onOpen)
        when {
            item.lacksPhoto -> NeedsPhoto(item.item.name, onClick = { photos.onTake(item) })
            photos.hasRoom && !item.photos.areAll -> OneMore(item, onClick = { photos.onTake(item) })
        }
        if (item.photos.noPhoto != null) {
            Text(stringResource(R.string.service_photo_without), style = MaterialTheme.typography.bodySmall, color = AppColors.Warning)
        }
    }
}

/** In the order taken; without [onOpen] they are only shown. */
@Composable
fun SmallPhotos(of: AskingItem, onOpen: ((ServicePhoto) -> Unit)? = null) {
    of.photos.taken.forEachIndexed { at, photo ->
        val spoken = spokenPhoto(at, of)
        val opens = onOpen?.let { Modifier.clickable(role = Role.Button) { it(photo) } } ?: Modifier
        Box(modifier = Modifier.size(SmallPhoto).clip(MaterialTheme.shapes.small).background(AppColors.Control).then(opens).semantics { contentDescription = spoken }) {
            rememberPicture(photo.jpeg, atLeast = SmallPhoto).pictureOrNull?.let {
                Image(it, contentDescription = null, contentScale = ContentScale.Crop, modifier = Modifier.fillMaxSize())
            }
        }
    }
}

@Composable
private fun spokenPhoto(at: Int, of: AskingItem) = stringResource(R.string.service_photo_spoken, at + 1, of.photos.taken.size, of.item.name)

@Composable
private fun NeedsPhoto(name: String, onClick: () -> Unit) {
    val spoken = stringResource(R.string.sale_photo_needed, name)
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(6.dp),
        modifier = Modifier
            .clip(PillShape)
            .border(2.dp, AppColors.Warning, PillShape)
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { contentDescription = spoken }
            .heightIn(min = 48.dp)
            .padding(horizontal = 16.dp),
    ) {
        Icon(painterResource(R.drawable.ic_camera), contentDescription = null, tint = AppColors.Warning, modifier = Modifier.size(18.dp))
        Text(
            stringResource(R.string.service_photo_needed),
            style = MaterialTheme.typography.titleSmall,
            color = AppColors.Warning,
            modifier = Modifier.weight(1f, fill = false).clearAndSetSemantics {},
        )
    }
}

@Composable
private fun OneMore(item: AskingItem, onClick: () -> Unit) {
    val spoken = stringResource(if (item.photos.taken.isEmpty()) R.string.service_photo_take else R.string.service_photo_take_more, item.item.name)
    Box(
        contentAlignment = Alignment.Center,
        modifier = Modifier
            .size(SmallPhoto)
            .clip(MaterialTheme.shapes.small)
            .background(AppColors.Control)
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { contentDescription = spoken },
    ) {
        Icon(painterResource(R.drawable.ic_camera), contentDescription = null, modifier = Modifier.size(24.dp))
    }
}

/** One [photo] of [of] in place of the sale; two fingers enlarge it. */
@Composable
fun LargePhoto(photo: ServicePhoto, of: AskingItem, onTakeAgain: () -> Unit, onRemove: () -> Unit, onBack: () -> Unit) {
    val spoken = spokenPhoto(of.photos.taken.indexOf(photo), of)
    BackHandler(onBack = onBack)
    Column(modifier = Modifier.fillMaxSize().background(Color.Black).topInset()) {
        BackBar(stringResource(R.string.service_photo_title, of.item.name), stringResource(R.string.service_photo_back), onBack)
        EnlargeablePhoto(photo.jpeg, spoken, Modifier.weight(1f))
        Row(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            modifier = Modifier.fillMaxWidth().padding(horizontal = ScreenMargin, vertical = 12.dp),
        ) {
            OutlinedPill(stringResource(R.string.sale_remove), onRemove, Modifier.weight(1f))
            OutlinedPill(stringResource(R.string.pay_take_again), onTakeAgain, Modifier.weight(1f))
        }
    }
}
