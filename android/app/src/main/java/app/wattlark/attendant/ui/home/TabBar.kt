package app.wattlark.attendant.ui.home

import androidx.annotation.DrawableRes
import androidx.annotation.StringRes
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.theme.AppColors

enum class Tab(@StringRes val label: Int, @DrawableRes val icon: Int, @DrawableRes val openIcon: Int) {
    Sell(R.string.tab_sell, R.drawable.ic_tab_sell, R.drawable.ic_tab_sell_filled),
    Queue(R.string.tab_queue, R.drawable.ic_tab_queue, R.drawable.ic_tab_queue_filled),
    Shift(R.string.tab_shift, R.drawable.ic_tab_shift, R.drawable.ic_tab_shift_filled),
    Stock(R.string.tab_stock, R.drawable.ic_tab_stock, R.drawable.ic_tab_stock_filled),
}

/** The open tab is white with a filled icon; the others are grey. */
@Composable
fun TabBar(open: Tab, onTab: (Tab) -> Unit) {
    NavigationBar(windowInsets = WindowInsets(0), containerColor = AppColors.Background) {
        Tab.entries.forEach { tab ->
            NavigationBarItem(
                selected = tab == open,
                onClick = { onTab(tab) },
                icon = { Icon(painterResource(if (tab == open) tab.openIcon else tab.icon), contentDescription = null) },
                label = { Text(stringResource(tab.label), style = MaterialTheme.typography.labelLarge, maxLines = 1, softWrap = false) },
                colors = NavigationBarItemDefaults.colors(
                    selectedIconColor = AppColors.Text,
                    selectedTextColor = AppColors.Text,
                    unselectedIconColor = AppColors.InactiveTab,
                    unselectedTextColor = AppColors.InactiveTab,
                    indicatorColor = Color.Transparent,
                ),
            )
        }
    }
}
