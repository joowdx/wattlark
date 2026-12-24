package app.wattlark.attendant.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.SheetValue
import androidx.compose.material3.Text
import androidx.compose.material3.rememberBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.lock.WindowUse
import app.wattlark.attendant.ui.offline.OfflineBar
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.PillShape

/** Every bottom sheet: it opens in full, and a swipe down, a tap outside or Back closes it. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AppSheet(onDismiss: () -> Unit, content: @Composable ColumnScope.() -> Unit) {
    val close = stringResource(R.string.sheet_close)
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = rememberBottomSheetState(SheetValue.Hidden, setOf(SheetValue.Hidden, SheetValue.Expanded)),
        shape = RoundedCornerShape(topStart = 18.dp, topEnd = 18.dp),
        containerColor = AppColors.Sheet,
        contentColor = AppColors.Text,
        scrimColor = Color.Black.copy(alpha = 0.62f),
        dragHandle = {
            Box(
                Modifier
                    .semantics { contentDescription = close }
                    .padding(vertical = 10.dp)
                    .size(36.dp, 4.dp)
                    .background(AppColors.GrabBar, PillShape),
            )
        },
    ) {
        WindowUse()
        Column(modifier = Modifier.fillMaxWidth().navigationBarsPadding()) {
            Column(modifier = Modifier.weight(1f, fill = false).padding(bottom = 16.dp), content = content)
            OfflineBar()
        }
    }
}

/** What a sheet is about: a picture, a name and one line of facts, over a divider. */
@Composable
fun SheetHead(title: String, facts: String?, picture: (@Composable (Modifier) -> Unit)? = null) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        modifier = Modifier.fillMaxWidth().padding(horizontal = ScreenMargin, vertical = 8.dp),
    ) {
        picture?.invoke(Modifier.size(52.dp))
        Column(modifier = Modifier.weight(1f)) {
            Text(title, style = MaterialTheme.typography.titleMedium, modifier = Modifier.semantics { heading() })
            facts?.let { Text(it, style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText) }
        }
    }
    HorizontalDivider(color = AppColors.Divider, modifier = Modifier.padding(top = 8.dp, bottom = 8.dp))
}

/** A 56 dp row that is one button. */
@Composable
fun SheetRow(
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    leading: @Composable () -> Unit,
    text: @Composable () -> Unit,
) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        modifier = modifier
            .fillMaxWidth()
            .clickable(enabled, role = Role.Button, onClick = onClick)
            .heightIn(min = 56.dp)
            .padding(horizontal = ScreenMargin, vertical = 6.dp),
    ) {
        leading()
        Box(modifier = Modifier.weight(1f)) { text() }
    }
}
