package life.openlife.ui

import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Checklist
import androidx.compose.material.icons.outlined.Link
import androidx.compose.material.icons.outlined.SmartToy
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.lifecycle.viewmodel.compose.viewModel
import life.openlife.di.AppContainer
import life.openlife.ui.connect.ConnectScreen
import life.openlife.ui.connect.ConnectViewModel
import life.openlife.ui.settings.SettingsScreen
import life.openlife.ui.settings.SettingsViewModel
import life.openlife.ui.tasks.TasksScreen
import life.openlife.ui.tasks.TasksViewModel

enum class Dest {
    Tasks,
    Connect,
    Assistant,
}

@Composable
fun OpenLifeRoot(container: AppContainer) {
    var dest by rememberSaveable { mutableStateOf(Dest.Tasks) }
    Scaffold(
        bottomBar = {
            NavigationBar {
                NavigationBarItem(
                    selected = dest == Dest.Tasks,
                    onClick = { dest = Dest.Tasks },
                    icon = { Icon(Icons.Outlined.Checklist, contentDescription = null) },
                    label = { Text("Задачі") },
                )
                NavigationBarItem(
                    selected = dest == Dest.Connect,
                    onClick = { dest = Dest.Connect },
                    icon = { Icon(Icons.Outlined.Link, contentDescription = null) },
                    label = { Text("Дім") },
                )
                NavigationBarItem(
                    selected = dest == Dest.Assistant,
                    onClick = { dest = Dest.Assistant },
                    icon = { Icon(Icons.Outlined.SmartToy, contentDescription = null) },
                    label = { Text("Асистент") },
                )
            }
        },
    ) { padding ->
        val modifier = Modifier.padding(padding)
        when (dest) {
            Dest.Tasks -> {
                val vm: TasksViewModel = viewModel(
                    factory = TasksViewModel.factory(container),
                )
                TasksScreen(vm = vm, modifier = modifier)
            }
            Dest.Connect -> {
                val vm: ConnectViewModel = viewModel(
                    factory = ConnectViewModel.factory(container),
                )
                ConnectScreen(vm = vm, modifier = modifier)
            }
            Dest.Assistant -> {
                val vm: SettingsViewModel = viewModel(
                    factory = SettingsViewModel.factory(container),
                )
                SettingsScreen(vm = vm, modifier = modifier)
            }
        }
    }
}
