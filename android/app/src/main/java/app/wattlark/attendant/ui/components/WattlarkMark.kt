package app.wattlark.attendant.ui.components

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.unit.Dp
import app.wattlark.attendant.R

/** The launcher's drawing has room around it, which a mark has not: so large the lark is 64 % of the circle. */
private const val FILL = 1.5f

/** Wattlark's mark in its white circle, as on the website. It is not read out: the name stands beside it. */
@Composable
fun WattlarkMark(side: Dp, modifier: Modifier = Modifier) = Box(
    contentAlignment = Alignment.Center,
    modifier = modifier.size(side).clip(CircleShape).background(Color.White),
) {
    Image(painterResource(R.drawable.ic_launcher_foreground), contentDescription = null, modifier = Modifier.requiredSize(side * FILL))
}
