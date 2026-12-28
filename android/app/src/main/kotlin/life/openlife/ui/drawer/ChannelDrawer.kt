package life.openlife.ui.drawer

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material.icons.outlined.ExpandMore
import androidx.compose.material.icons.outlined.Folder
import androidx.compose.material.icons.outlined.MoreVert
import androidx.compose.material.icons.outlined.Settings
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ModalDrawerSheet
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import life.openlife.data.repo.ChannelItem
import life.openlife.data.repo.DrawerUiState
import life.openlife.data.repo.FolderItem

private val DrawerBackground = Color(0xFF0B0B0B)
private val DrawerOn = Color(0xFFF5F5F5)
private val DrawerMuted = Color(0xFF8E8E93)
private val DrawerSelected = Color(0xFF2A2A2C)
private val DrawerHairline = Color(0xFF2C2C2E)
private val DrawerAccent = Color(0xFFE8A07A)
private val Connector = Color(0xFF5C5C5E)

@Composable
fun ChannelDrawerSheet(
    state: DrawerUiState,
    onSelectChannel: (String) -> Unit,
    onToggleFolder: (String) -> Unit,
    onNewChannel: () -> Unit,
    onNewChannelInFolder: (String) -> Unit,
    onEditChannel: (ChannelItem) -> Unit = {},
    onSettings: () -> Unit = {},
    modifier: Modifier = Modifier,
) {
    ModalDrawerSheet(
        modifier = modifier
            .fillMaxHeight()
            .widthIn(min = 300.dp, max = 360.dp)
            .testTag("channel_drawer"),
        drawerContainerColor = DrawerBackground,
        drawerContentColor = DrawerOn,
        drawerShape = RectangleShape,
        windowInsets = WindowInsets(0, 0, 0, 0),
    ) {
        ChannelDrawerContent(
            state = state,
            onSelectChannel = onSelectChannel,
            onToggleFolder = onToggleFolder,
            onNewChannel = onNewChannel,
            onNewChannelInFolder = onNewChannelInFolder,
            onEditChannel = onEditChannel,
            onSettings = onSettings,
        )
    }
}

@Composable
fun ChannelDrawerContent(
    state: DrawerUiState,
    onSelectChannel: (String) -> Unit,
    onToggleFolder: (String) -> Unit,
    onNewChannel: () -> Unit,
    onNewChannelInFolder: (String) -> Unit,
    onEditChannel: (ChannelItem) -> Unit = {},
    onSettings: () -> Unit = {},
    modifier: Modifier = Modifier,
) {
    Column(
        modifier = modifier
            .fillMaxHeight()
            .background(DrawerBackground)
            .windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Top))
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 20.dp),
    ) {
        DrawerHeader(onSettings = onSettings)
        Spacer(Modifier.height(12.dp))
        HorizontalDivider(color = DrawerHairline)
        Spacer(Modifier.height(16.dp))
        DefaultChannelRow(
            channel = state.defaultChannel,
            selected = state.selectedChannelId == state.defaultChannel.id,
            onClick = { onSelectChannel(state.defaultChannel.id) },
        )
        Spacer(Modifier.height(20.dp))
        state.folders.forEach { folder ->
            FolderRow(
                folder = folder,
                selectedChannelId = state.selectedChannelId,
                onToggle = { onToggleFolder(folder.id) },
                onSelectChannel = onSelectChannel,
                onNewChannel = { onNewChannelInFolder(folder.id) },
                onEditChannel = onEditChannel,
            )
            Spacer(Modifier.height(8.dp))
        }
        Spacer(Modifier.height(8.dp))
        NewChannelRow(onClick = onNewChannel)
    }
}

@Composable
private fun DrawerHeader(onSettings: () -> Unit) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        Box(
            modifier = Modifier
                .size(32.dp)
                .clip(CircleShape)
                .background(DrawerAccent),
            contentAlignment = Alignment.Center,
        ) {
            Text(
                text = "OL",
                color = Color(0xFF1A120E),
                fontWeight = FontWeight.Bold,
                fontSize = 11.sp,
            )
        }
        Spacer(Modifier.width(10.dp))
        Text(
            text = "OpenLife",
            color = DrawerOn,
            fontWeight = FontWeight.SemiBold,
            fontSize = 22.sp,
            modifier = Modifier.weight(1f),
        )
        IconButton(
            onClick = onSettings,
            modifier = Modifier.testTag("open_settings"),
        ) {
            Icon(
                imageVector = Icons.Outlined.Settings,
                contentDescription = "Налаштування",
                tint = DrawerMuted,
            )
        }
    }
}

@Composable
private fun DefaultChannelRow(
    channel: ChannelItem,
    selected: Boolean,
    onClick: () -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(20.dp))
            .background(if (selected) DrawerSelected else Color.Transparent)
            .clickable(onClick = onClick)
            .semantics { this.selected = selected }
            .testTag("channel_${channel.id}")
            .padding(horizontal = 12.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(
            imageVector = channel.icon.toImageVector(),
            contentDescription = null,
            tint = channel.icon.toTint(),
            modifier = Modifier.size(22.dp),
        )
        Spacer(Modifier.width(12.dp))
        Column {
            Text(
                text = channel.name,
                color = DrawerOn,
                fontWeight = FontWeight.Medium,
                fontSize = 16.sp,
            )
            channel.description?.let { subtitle ->
                Text(
                    text = subtitle,
                    color = DrawerMuted,
                    fontSize = 13.sp,
                )
            }
        }
    }
}

@Composable
private fun FolderRow(
    folder: FolderItem,
    selectedChannelId: String,
    onToggle: () -> Unit,
    onSelectChannel: (String) -> Unit,
    onNewChannel: () -> Unit,
    onEditChannel: (ChannelItem) -> Unit,
) {
    Column {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(12.dp))
                .clickable(onClick = onToggle)
                .testTag("folder_${folder.id}")
                .padding(horizontal = 4.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(
                imageVector = Icons.Outlined.Folder,
                contentDescription = null,
                tint = DrawerOn,
                modifier = Modifier.size(20.dp),
            )
            Spacer(Modifier.width(10.dp))
            Text(
                text = folder.name,
                color = DrawerOn,
                fontWeight = FontWeight.Medium,
                fontSize = 16.sp,
                modifier = Modifier.weight(1f),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            if (folder.expanded) {
                Icon(
                    imageVector = Icons.Outlined.ExpandMore,
                    contentDescription = "Згорнути",
                    tint = DrawerMuted,
                    modifier = Modifier.size(20.dp),
                )
            } else {
                Text(
                    text = "›  ${folder.channels.size}",
                    color = DrawerMuted,
                    fontSize = 14.sp,
                )
            }
            IconButton(
                onClick = onNewChannel,
                modifier = Modifier
                    .size(32.dp)
                    .testTag("folder_add_${folder.id}"),
            ) {
                Icon(
                    imageVector = Icons.Outlined.Add,
                    contentDescription = "Новий канал у теці",
                    tint = DrawerOn,
                    modifier = Modifier.size(18.dp),
                )
            }
        }
        if (folder.expanded) {
            folder.channels.forEach { channel ->
                NestedChannelRow(
                    channel = channel,
                    selected = selectedChannelId == channel.id,
                    onClick = { onSelectChannel(channel.id) },
                    onEdit = { onEditChannel(channel) },
                )
            }
        }
    }
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun NestedChannelRow(
    channel: ChannelItem,
    selected: Boolean,
    onClick: () -> Unit,
    onEdit: () -> Unit,
) {
    var menuOpen by remember(channel.id) { mutableStateOf(false) }
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(16.dp))
            .background(if (selected) DrawerSelected else Color.Transparent)
            .combinedClickable(
                onClick = onClick,
                onLongClick = { menuOpen = true },
            )
            .testTag("channel_${channel.id}")
            .padding(end = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        ConnectorMark(Modifier.size(width = 28.dp, height = 48.dp))
        Icon(
            imageVector = channel.icon.toImageVector(),
            contentDescription = null,
            tint = channel.icon.toTint(),
            modifier = Modifier.size(20.dp),
        )
        Spacer(Modifier.width(10.dp))
        Column(
            modifier = Modifier
                .weight(1f)
                .padding(vertical = 8.dp),
            verticalArrangement = Arrangement.Center,
        ) {
            Text(
                text = channel.name,
                color = DrawerOn,
                fontWeight = FontWeight.Medium,
                fontSize = 16.sp,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            channel.description?.let { subtitle ->
                Text(
                    text = subtitle,
                    color = DrawerMuted,
                    fontSize = 13.sp,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
        Box {
            IconButton(
                onClick = { menuOpen = true },
                modifier = Modifier
                    .size(32.dp)
                    .testTag("channel_menu_${channel.id}"),
            ) {
                Icon(
                    imageVector = Icons.Outlined.MoreVert,
                    contentDescription = "Дії з каналом",
                    tint = DrawerMuted,
                    modifier = Modifier.size(18.dp),
                )
            }
            DropdownMenu(
                expanded = menuOpen,
                onDismissRequest = { menuOpen = false },
            ) {
                DropdownMenuItem(
                    text = { Text("Редагувати") },
                    onClick = {
                        menuOpen = false
                        onEdit()
                    },
                    modifier = Modifier.testTag("edit_channel_${channel.id}"),
                )
                DropdownMenuItem(
                    text = { Text("Видалити") },
                    onClick = {
                        menuOpen = false
                        onEdit()
                    },
                    modifier = Modifier.testTag("delete_channel_${channel.id}"),
                )
            }
        }
    }
}

@Composable
private fun ConnectorMark(modifier: Modifier = Modifier) {
    Canvas(modifier = modifier) {
        val x = size.width * 0.45f
        val midY = size.height * 0.5f
        val stroke = 2.dp.toPx()
        drawLine(
            color = Connector,
            start = Offset(x, 0f),
            end = Offset(x, midY),
            strokeWidth = stroke,
            cap = StrokeCap.Round,
        )
        drawLine(
            color = Connector,
            start = Offset(x, midY),
            end = Offset(size.width, midY),
            strokeWidth = stroke,
            cap = StrokeCap.Round,
        )
    }
}

@Composable
private fun NewChannelRow(onClick: () -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(12.dp))
            .clickable(onClick = onClick)
            .testTag("new_channel")
            .padding(horizontal = 4.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(
            imageVector = Icons.Outlined.Add,
            contentDescription = null,
            tint = DrawerOn,
            modifier = Modifier.size(20.dp),
        )
        Spacer(Modifier.width(10.dp))
        Text(
            text = "Новий канал",
            color = DrawerOn,
            fontWeight = FontWeight.Medium,
            fontSize = 16.sp,
        )
    }
}
