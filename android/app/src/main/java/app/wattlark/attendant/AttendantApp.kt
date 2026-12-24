package app.wattlark.attendant

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.navigation.NavHostController
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.rememberNavController
import app.wattlark.attendant.ui.components.BusyIndicator
import app.wattlark.attendant.ui.components.FormScreen
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.enrol.EnrolScreen
import app.wattlark.attendant.ui.enrol.EnrolViewModel
import app.wattlark.attendant.ui.home.HomeScreen
import app.wattlark.attendant.ui.offline.OfflineBarHost
import app.wattlark.attendant.ui.signin.SignInScreen
import app.wattlark.attendant.ui.signin.SignInViewModel
import app.wattlark.attendant.ui.theme.HeaderColors
import kotlinx.serialization.Serializable

@Serializable
object LoadingRoute

@Serializable
object EnrolRoute

@Serializable
object SignInRoute

@Serializable
object HomeRoute

/**
 * The root follows [AppContainer.screen] (contracts/app-ui.md "Navigation"): no device → enrol, no
 * session → sign in (with the 401's reason), else home.
 */
@Composable
fun AttendantApp(container: AppContainer) {
    val navController = rememberNavController()
    val screen by container.screen.collectAsStateWithLifecycle(Screen.Loading)

    LaunchedEffect(screen::class) { navController.show(screen) }

    OfflineBarHost(container) {
        Surface(modifier = Modifier.fillMaxSize()) {
            NavHost(navController = navController, startDestination = LoadingRoute) {
                composable<LoadingRoute> {
                    Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                        BusyIndicator()
                    }
                }
                composable<EnrolRoute> {
                    EnrolScreen(viewModel { EnrolViewModel(container) }, reason = (screen as? Screen.Enrol)?.reason)
                }
                composable<SignInRoute> {
                    SignInScreen(viewModel { SignInViewModel(container) }, reason = (screen as? Screen.SignIn)?.reason)
                }
                composable<HomeRoute> {
                    HomeScreen(container)
                }
            }
        }
    }
}

/** Replaces the whole back stack: Back never returns to a screen the app has left behind. */
private fun NavHostController.show(screen: Screen) {
    val route: Any = when (screen) {
        Screen.Loading -> return
        is Screen.Enrol -> EnrolRoute
        is Screen.SignIn -> SignInRoute
        is Screen.Home -> HomeRoute
    }
    navigate(route) {
        popUpTo(graph.id) { inclusive = true }
        launchSingleTop = true
    }
}
