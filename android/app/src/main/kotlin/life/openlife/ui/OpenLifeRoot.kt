package life.openlife.ui

import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Checklist
import androidx.compose.material.icons.outlined.Link
import androidx.compose.material.icons.outlined.SmartToy
import androidx.compose.material3.DrawerValue
import androidx.compose.material3.Icon
import androidx.compose.material3.ModalNavigationDrawer
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.rememberDrawerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import kotlinx.coroutines.launch
import life.openlife.data.repo.DEFAULT_CHANNEL_ID
import life.openlife.di.AppContainer
import life.openlife.ui.chat.ChannelChatScreen
import life.openlife.ui.connect.ConnectScreen
import life.openlife.ui.connect.ConnectViewModel
import life.openlife.ui.drawer.ChannelDrawerSheet
import life.openlife.ui.drawer.ChannelEditDialog
import life.openlife.ui.drawer.DrawerViewModel
import life.openlife.ui.drawer.NewChannelDialog
import life.openlife.ui.drawer.folderNameFor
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
    val drawerState = rememberDrawerState(DrawerValue.Closed)
    val scope = rememberCoroutineScope()
    val drawerVm: DrawerViewModel = viewModel(factory = DrawerViewModel.factory(container))
    val drawerUi by drawerVm.ui.collectAsStateWithLifecycle()
    var showNewChannel by rememberSaveable { mutableStateOf(false) }
    var newChannelFolderId by rememberSaveable { mutableStateOf<String?>(null) }
    var editingChannelId by rememberSaveable { mutableStateOf<String?>(null) }
    val openDrawer: () -> Unit = { scope.launch { drawerState.open() } }
    val selected = drawerUi.folders
        .flatMap { it.channels }
        .find { it.id == drawerUi.selectedChannelId }
    val editingChannel = drawerUi.folders
        .flatMap { it.channels }
        .find { it.id == editingChannelId }

    ModalNavigationDrawer(
        drawerState = drawerState,
        drawerContent = {
            ChannelDrawerSheet(
                state = drawerUi,
                onSelectChannel = { id ->
                    drawerVm.selectChannel(id)
                    dest = Dest.Tasks
                    scope.launch { drawerState.close() }
                },
                onToggleFolder = drawerVm::toggleFolder,
                onNewChannel = {
                    newChannelFolderId = null
                    showNewChannel = true
                },
                onNewChannelInFolder = { folderId ->
                    newChannelFolderId = folderId
                    showNewChannel = true
                },
                onEditChannel = { channel ->
                    editingChannelId = channel.id
                },
                onSettings = {
                    dest = Dest.Assistant
                    scope.launch { drawerState.close() }
                },
            )
        },
    ) {
        Scaffold(
            bottomBar = {
                NavigationBar {
                    NavigationBarItem(
                        selected = dest == Dest.Tasks,
                        onClick = { dest = Dest.Tasks },
                        icon = { Icon(Icons.Outlined.Checklist, contentDescription = null) },
                        label = { Text("Чат") },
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
                        label = { Text("Налаштування") },
                    )
                }
            },
        ) { padding ->
            val modifier = Modifier.padding(padding)
            when (dest) {
                Dest.Tasks -> {
                    val inbox = drawerUi.selectedChannelId == drawerUi.defaultChannel.id ||
                        drawerUi.selectedChannelId == DEFAULT_CHANNEL_ID
                    if (inbox || selected == null) {
                        val vm: TasksViewModel = viewModel(
                            factory = TasksViewModel.factory(container),
                        )
                        TasksScreen(vm = vm, onOpenDrawer = openDrawer, modifier = modifier)
                    } else {
                        ChannelChatScreen(
                            channel = selected,
                            onOpenDrawer = openDrawer,
                            modifier = modifier,
                        )
                    }
                }
                Dest.Connect -> {
                    val vm: ConnectViewModel = viewModel(
                        factory = ConnectViewModel.factory(container),
                    )
                    ConnectScreen(vm = vm, onOpenDrawer = openDrawer, modifier = modifier)
                }
                Dest.Assistant -> {
                    val vm: SettingsViewModel = viewModel(
                        factory = SettingsViewModel.factory(container),
                    )
                    SettingsScreen(
                        vm = vm,
                        onOpenDrawer = openDrawer,
                        onClose = { dest = Dest.Tasks },
                        modifier = modifier,
                    )
                }
            }
        }
    }

    if (showNewChannel) {
        NewChannelDialog(
            folderName = folderNameFor(drawerUi, newChannelFolderId),
            onDismiss = { showNewChannel = false },
            onConfirm = { name, folderName ->
                drawerVm.createChannel(name, folderName)
                showNewChannel = false
            },
        )
    }

    editingChannel?.let { channel ->
        ChannelEditDialog(
            channel = channel,
            folderName = folderNameFor(drawerUi, channel.folderId),
            onDismiss = { editingChannelId = null },
            onSave = { name, folderName, description ->
                drawerVm.updateChannel(channel.id, name, folderName, description)
                editingChannelId = null
            },
            onDelete = {
                drawerVm.deleteChannel(channel.id)
                editingChannelId = null
            },
        )
    }
}
