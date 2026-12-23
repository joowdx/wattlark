package app.wattlark.attendant.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp

/** A screen with one thing to do: scrolling content under a coloured header, and a [foot] that stays. */
@Composable
fun FormScreen(header: Color, foot: @Composable ColumnScope.() -> Unit, content: @Composable ColumnScope.() -> Unit) {
    Column(modifier = Modifier.fillMaxSize()) {
        Column(
            modifier = Modifier
                .weight(1f)
                .verticalScroll(rememberScrollState())
                .headerFade(header)
                .topInset()
                .fillMaxWidth()
                .padding(horizontal = ScreenMargin)
                .padding(top = 72.dp, bottom = 16.dp),
            content = content,
        )
        Column(
            verticalArrangement = Arrangement.spacedBy(12.dp),
            modifier = Modifier.padding(horizontal = ScreenMargin).padding(top = 8.dp, bottom = 12.dp),
            content = foot,
        )
    }
}
