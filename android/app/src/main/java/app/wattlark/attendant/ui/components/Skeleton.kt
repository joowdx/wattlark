package app.wattlark.attendant.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.theme.AppColors

/** Blocks in the shape of what is coming: row heights in dp, each cut in [columns]. */
@Composable
fun Skeleton(vararg rowsDp: Int, modifier: Modifier = Modifier, columns: Int = 1) {
    val loading = stringResource(R.string.loading)
    Column(verticalArrangement = Arrangement.spacedBy(12.dp), modifier = modifier.fillMaxWidth().semantics { contentDescription = loading }) {
        rowsDp.forEach { height ->
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                repeat(columns) { Box(Modifier.weight(1f).height(height.dp).background(AppColors.Sheet, MaterialTheme.shapes.medium)) }
            }
        }
    }
}
