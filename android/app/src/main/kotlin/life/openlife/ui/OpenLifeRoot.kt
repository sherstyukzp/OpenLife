package life.openlife.ui

import androidx.compose.material3.DrawerValue
import androidx.compose.material3.ModalNavigationDrawer
import androidx.compose.material3.rememberDrawerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import kotlinx.coroutines.launch
import life.openlife.di.AppContainer
import life.openlife.ui.chat.ChannelChatScreen
import life.openlife.ui.chat.ChatViewModel
import life.openlife.ui.connect.ConnectScreen
import life.openlife.ui.connect.ConnectViewModel
import life.openlife.ui.drawer.ChannelDrawerSheet
import life.openlife.ui.drawer.ChannelEditDialog
import life.openlife.ui.drawer.DrawerViewModel
import life.openlife.ui.drawer.NewChannelDialog
import life.openlife.ui.drawer.folderNameFor
import life.openlife.ui.settings.SettingsScreen
import life.openlife.ui.settings.SettingsViewModel

enum class Dest {
    Chat,
    Settings,
    Connect,
}

@Composable
fun OpenLifeRoot(container: AppContainer) {
    val session by container.session.session.collectAsStateWithLifecycle()
    if (!session.hasEnteredApp) {
        val vm: ConnectViewModel = viewModel(factory = ConnectViewModel.factory(container))
        ConnectScreen(vm = vm)
        return
    }
    SignedInApp(container, session.signedIn)
}

@Composable
private fun SignedInApp(container: AppContainer, signedIn: Boolean) {
    val liveSession by container.session.session.collectAsStateWithLifecycle()
    var dest by rememberSaveable { mutableStateOf(Dest.Chat) }
    LaunchedEffect(liveSession.signedIn, dest) {
        if (liveSession.signedIn && dest == Dest.Connect) {
            dest = Dest.Chat
        }
    }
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

    when (dest) {
        Dest.Connect -> {
            val vm: ConnectViewModel = viewModel(factory = ConnectViewModel.factory(container))
            ConnectScreen(
                vm = vm,
                showOfflineEntry = false,
                onDismiss = { dest = Dest.Settings },
            )
            return
        }
        Dest.Chat, Dest.Settings -> Unit
    }

    ModalNavigationDrawer(
        drawerState = drawerState,
        drawerContent = {
            ChannelDrawerSheet(
                state = drawerUi,
                onSelectChannel = { id ->
                    drawerVm.selectChannel(id)
                    dest = Dest.Chat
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
                    dest = Dest.Settings
                    scope.launch { drawerState.close() }
                },
            )
        },
    ) {
        when (dest) {
            Dest.Chat -> {
                val channel = selected ?: drawerUi.defaultChannel
                val vm: ChatViewModel = viewModel(
                    key = channel.id,
                    factory = ChatViewModel.factory(container, channel),
                )
                ChannelChatScreen(vm = vm, onOpenDrawer = openDrawer)
            }
            Dest.Settings -> {
                val vm: SettingsViewModel = viewModel(
                    factory = SettingsViewModel.factory(container),
                )
                SettingsScreen(
                    vm = vm,
                    onOpenDrawer = openDrawer,
                    onClose = { dest = Dest.Chat },
                    onOpenConnect = { dest = Dest.Connect },
                    signedIn = signedIn,
                )
            }
            Dest.Connect -> Unit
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