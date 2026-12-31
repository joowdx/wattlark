package app.wattlark.attendant

import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.navigation.NavHostController
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.rememberNavController
import app.wattlark.attendant.ui.components.BusyIndicator
import app.wattlark.attendant.ui.enrol.EnrolScreen
import app.wattlark.attendant.ui.enrol.EnrolViewModel
import app.wattlark.attendant.ui.home.HomeScreen
import app.wattlark.attendant.ui.lock.ChoosePinScreen
import app.wattlark.attendant.ui.lock.ChoosePinViewModel
import app.wattlark.attendant.ui.lock.LocalOnUse
import app.wattlark.attendant.ui.lock.LockScreen
import app.wattlark.attendant.ui.lock.WindowUse
import app.wattlark.attendant.ui.offline.OfflineBarHost
import app.wattlark.attendant.ui.signin.SignInScreen
import app.wattlark.attendant.ui.signin.SignInViewModel
import app.wattlark.attendant.ui.update.AppUpdateHost
import kotlinx.serialization.Serializable

@Serializable
object LoadingRoute

@Serializable
object EnrolRoute

@Serializable
object SignInRoute

/** Its own entry for each attendant, so that no one finds what another one typed. */
@Serializable
data class HomeRoute(val userId: String)

@Serializable
object LockRoute

@Serializable
object ChoosePinRoute

/**
 * The root follows [AppContainer.screen] (contracts/app-ui.md "Navigation"): no device → enrol, no
 * session → sign in (with the 401's reason), locked → the PIN (013 US7), else home.
 */
@Composable
fun AttendantApp(container: AppContainer) {
    val navController = rememberNavController()
    val screen by container.screen.collectAsStateWithLifecycle(Screen.Loading)

    val route = screen.route()
    LaunchedEffect(route) { route?.let { navController.show(it, home = screen.home()) } }

    CompositionLocalProvider(LocalOnUse provides container.lock::used) {
        WindowUse()
        OfflineBarHost(container) {
            Surface(modifier = Modifier.fillMaxSize()) {
                // Nothing of the shop fades out behind the lock.
                NavHost(
                    navController = navController,
                    startDestination = LoadingRoute,
                    enterTransition = { EnterTransition.None },
                    exitTransition = { ExitTransition.None },
                ) {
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
                    composable<LockRoute> {
                        (screen as? Screen.Locked)?.let { LockScreen(container, it.user) }
                    }
                    composable<ChoosePinRoute> {
                        (screen as? Screen.ChoosePin)?.user?.let {
                            ChoosePinScreen(viewModel(key = it.id) { ChoosePinViewModel(container, it.id) })
                        }
                    }
                }
            }
        }
        AppUpdateHost(container)
    }
}

private fun Screen.route(): Any? = when (this) {
    Screen.Loading -> null
    is Screen.Enrol -> EnrolRoute
    is Screen.SignIn -> SignInRoute
    is Screen.Home -> home()
    is Screen.Locked -> LockRoute
    is Screen.ChoosePin -> ChoosePinRoute
}

/** The home that this screen is, or that waits behind it. */
private fun Screen.home(): HomeRoute? = when (this) {
    is Screen.Home -> HomeRoute(user.id)
    is Screen.Locked -> HomeRoute(user.id)
    is Screen.ChoosePin -> HomeRoute(user.id)
    else -> null
}

/** Replaces the back stack, all but the [home] behind [route]: Back never returns to a screen the app has left. */
private fun NavHostController.show(route: Any, home: HomeRoute?) {
    val waiting = home?.takeIf(::has)
    if (route == waiting) {
        popBackStack(route, inclusive = false)
        return
    }
    navigate(route) {
        if (waiting != null) popUpTo(waiting) else popUpTo(graph.id) { inclusive = true }
        launchSingleTop = true
    }
}

private fun NavHostController.has(route: HomeRoute) = try {
    getBackStackEntry(route)
    true
} catch (_: IllegalArgumentException) {
    false
}
