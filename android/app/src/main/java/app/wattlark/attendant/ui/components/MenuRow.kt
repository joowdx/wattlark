package app.wattlark.attendant.ui.components

import androidx.annotation.DrawableRes
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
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
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.ui.theme.AppColors

/** A row of the account sheet and of Settings. Without [onClick] it only tells. */
@Composable
fun MenuRow(@DrawableRes icon: Int, label: String, value: String? = null, updateReady: Boolean = false, onClick: (() -> Unit)? = null) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.dp),
        modifier = Modifier
            .fillMaxWidth()
            .then(onClick?.let { Modifier.clickable(role = Role.Button, onClick = it) } ?: Modifier.semantics(mergeDescendants = true) {})
            .heightIn(min = 60.dp)
            .padding(horizontal = ScreenMargin, vertical = 8.dp),
    ) {
        Icon(painterResource(icon), contentDescription = null, tint = AppColors.Icon, modifier = Modifier.size(24.dp))
        Column(modifier = Modifier.weight(1f)) {
            Text(label, style = MaterialTheme.typography.titleSmall)
            value?.let { Text(it, style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText) }
        }
        if (updateReady) ReadyDot()
    }
}
