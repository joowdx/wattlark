package app.wattlark.attendant.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.ui.offline.OfflineBar
import app.wattlark.attendant.ui.theme.AppColors

/** What one form is at most wide, its margin included, as on the website. */
val FormWidth = 440.dp

/** In the middle of a screen that is wider. */
fun Modifier.formWidth(max: Dp = FormWidth): Modifier = fillMaxWidth().wrapContentWidth().widthIn(max = max).fillMaxWidth()

/** A screen with one thing to do. */
@Composable
fun FormScreen(header: Color, foot: @Composable ColumnScope.() -> Unit = {}, content: @Composable ColumnScope.() -> Unit) {
    Column(modifier = Modifier.fillMaxSize().sideAndBottomInset()) {
        Form(header, Modifier.weight(1f), foot, content)
        OfflineBar()
    }
}

/** Scrolling content under a coloured header, and a [foot] that stays. */
@Composable
fun Form(header: Color, modifier: Modifier = Modifier, foot: @Composable ColumnScope.() -> Unit = {}, content: @Composable ColumnScope.() -> Unit) {
    Column(modifier = modifier) {
        Column(
            modifier = Modifier
                .weight(1f)
                .verticalScroll(rememberScrollState())
                .headerFade(header)
                .topInset()
                .formWidth()
                .padding(horizontal = ScreenMargin)
                .padding(top = 72.dp, bottom = 16.dp),
            content = content,
        )
        Column(
            verticalArrangement = Arrangement.spacedBy(12.dp),
            modifier = Modifier.formWidth().padding(horizontal = ScreenMargin).padding(top = 8.dp, bottom = 12.dp),
            content = foot,
        )
    }
}

/** Sheet-coloured ground for messages and codes on a coloured header, where they stay readable. */
@Composable
fun Panel(modifier: Modifier = Modifier, content: @Composable () -> Unit) {
    Box(modifier = modifier.fillMaxWidth().background(AppColors.Sheet, MaterialTheme.shapes.medium).padding(14.dp)) { content() }
}
