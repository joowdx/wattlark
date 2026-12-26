package app.wattlark.attendant.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.LocalTablet
import app.wattlark.attendant.ui.theme.PillShape

private val Gap = 8.dp

/** Both sides of a small photo in a row. */
@Composable
internal fun photoSize(): Dp = if (LocalTablet.current) 72.dp else 60.dp

/** The row of one single item: which one it is, and how many photos it has. */
class ItemRow(
    /** "Helmet cleaning 2", as it is read. */
    val label: String,
    /** Null for the only one. */
    val number: Int?,
    val photos: Int,
    val lacksPhoto: Boolean,
    /** Why it has no photo. */
    val why: String?,
)

/** What does not fit on the one line of photos is counted on the last. [photo] draws one, by its place; without [onTake] there are all. */
@Composable
fun ItemPhotos(
    row: ItemRow,
    onOpen: (Int) -> Unit,
    onTake: (() -> Unit)?,
    onRemove: (() -> Unit)?,
    modifier: Modifier = Modifier,
    photo: @Composable (at: Int, size: Dp) -> Unit,
) {
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp), modifier = modifier.fillMaxWidth()) {
        row.number?.let { Number(it) }
        Box(modifier = Modifier.weight(1f)) {
            if (row.photos == 0) WithoutPhoto(row, onTake) else OneLine(row, onOpen, onTake, photo)
        }
        onRemove?.let {
            CompositionLocalProvider(LocalContentColor provides AppColors.SecondaryOnColor) {
                RoundButton(R.drawable.ic_close, stringResource(R.string.sale_remove_one, row.label), it, filled = false)
            }
        }
    }
}

/** Not read: each photo and button of the row says it. */
@Composable
private fun Number(number: Int) {
    Box(contentAlignment = Alignment.Center, modifier = Modifier.defaultMinSize(32.dp, 32.dp).clip(CircleShape).background(AppColors.Control).clearAndSetSemantics {}) {
        Text("$number", style = MaterialTheme.typography.titleSmall)
    }
}

@Composable
private fun OneLine(row: ItemRow, onOpen: (Int) -> Unit, onTake: (() -> Unit)?, photo: @Composable (at: Int, size: Dp) -> Unit) {
    val size = photoSize()
    BoxWithConstraints {
        val places = ((maxWidth + Gap) / (size + Gap)).toInt() - if (onTake == null) 0 else 1
        val shown = row.photos.coerceAtMost(places.coerceAtLeast(1))
        Row(horizontalArrangement = Arrangement.spacedBy(Gap)) {
            repeat(shown) { at ->
                PhotoPlate(stringResource(R.string.service_photo_spoken, at + 1, row.photos, row.label), size, onOpen = { onOpen(at) }) {
                    photo(at, size)
                    if (at == shown - 1 && row.photos > shown) MoreOf(row.photos - shown)
                }
            }
            onTake?.let { OneMore(row.label, size, it) }
        }
    }
}

/** One small photo, read as [spoken]; without [onOpen] it is only shown. */
@Composable
internal fun PhotoPlate(spoken: String, size: Dp, modifier: Modifier = Modifier, onOpen: (() -> Unit)? = null, content: @Composable () -> Unit) {
    val opens = onOpen?.let { Modifier.clickable(role = Role.Button, onClick = it) } ?: Modifier
    Box(
        contentAlignment = Alignment.Center,
        modifier = modifier.size(size).clip(MaterialTheme.shapes.small).background(AppColors.Control).then(opens).semantics { contentDescription = spoken },
    ) { content() }
}

@Composable
private fun MoreOf(count: Int) {
    Box(contentAlignment = Alignment.Center, modifier = Modifier.fillMaxSize().background(Color.Black.copy(alpha = 0.62f))) {
        Text(stringResource(R.string.service_photo_more, count), style = MaterialTheme.typography.titleMedium, softWrap = false)
    }
}

@Composable
private fun OneMore(label: String, size: Dp, onClick: () -> Unit) {
    val spoken = stringResource(R.string.service_photo_take_more, label)
    Box(
        contentAlignment = Alignment.Center,
        modifier = Modifier
            .size(size)
            .clip(MaterialTheme.shapes.small)
            .border(1.dp, AppColors.Edge, MaterialTheme.shapes.small)
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { contentDescription = spoken },
    ) {
        Icon(painterResource(R.drawable.ic_camera), contentDescription = null, modifier = Modifier.size(24.dp))
    }
}

@Composable
private fun WithoutPhoto(row: ItemRow, onTake: (() -> Unit)?) {
    FlowRow(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp), itemVerticalAlignment = Alignment.CenterVertically) {
        onTake?.let { TakePhotoPill(row, it) }
        row.why?.let { Text(it, style = MaterialTheme.typography.bodySmall, color = AppColors.Warning) }
    }
}

@Composable
private fun TakePhotoPill(row: ItemRow, onClick: () -> Unit) {
    val spoken = stringResource(R.string.service_photo_take, row.label)
    val needed = stringResource(R.string.service_photo_needed)
    val color = if (row.lacksPhoto) AppColors.Warning else AppColors.Text
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        modifier = Modifier
            .clip(PillShape)
            .border(if (row.lacksPhoto) 2.dp else 1.dp, if (row.lacksPhoto) AppColors.Warning else AppColors.Edge, PillShape)
            .clickable(role = Role.Button, onClick = onClick)
            .semantics {
                contentDescription = spoken
                if (row.lacksPhoto) stateDescription = needed
            }
            .heightIn(min = 48.dp)
            .padding(horizontal = 18.dp),
    ) {
        Icon(painterResource(R.drawable.ic_camera), contentDescription = null, tint = color, modifier = Modifier.size(24.dp))
        Text(
            stringResource(R.string.service_photo_take_one),
            style = MaterialTheme.typography.titleSmall,
            color = color,
            modifier = Modifier.weight(1f, fill = false).clearAndSetSemantics {},
        )
    }
}
