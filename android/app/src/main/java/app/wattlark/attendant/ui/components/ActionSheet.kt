package app.wattlark.attendant.ui.components

import androidx.annotation.DrawableRes
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource

class SheetAction(@DrawableRes val icon: Int, val label: String, val onClick: () -> Unit)

/** What can be done with one thing: its picture, name and facts, then a row per action. */
@Composable
fun ActionSheet(title: String, facts: String, actions: List<SheetAction>, onDismiss: () -> Unit, picture: (@Composable (Modifier) -> Unit)? = null) {
    AppSheet(onDismiss) {
        Column(modifier = Modifier.verticalScroll(rememberScrollState())) {
            SheetHead(title, facts, picture)
            actions.forEach { action ->
                SheetRow(action.onClick, leading = { Icon(painterResource(action.icon), contentDescription = null) }) {
                    Text(action.label, style = MaterialTheme.typography.titleSmall)
                }
            }
        }
    }
}
