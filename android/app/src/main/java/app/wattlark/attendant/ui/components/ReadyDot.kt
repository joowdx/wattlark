package app.wattlark.attendant.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.theme.AppColors

/** The way to an update that can be installed. */
@Composable
fun ReadyDot(modifier: Modifier = Modifier, side: Dp = 10.dp) {
    val spoken = stringResource(R.string.update_ready)
    Box(modifier.size(side).background(AppColors.Warning, CircleShape).semantics { contentDescription = spoken })
}
