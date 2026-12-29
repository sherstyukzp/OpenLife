package life.openlife.ui.chat

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.CloudOff
import androidx.compose.material.icons.outlined.Sync
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import life.openlife.data.chat.ChatRole
import life.openlife.data.chat.ChatUiMessage
import life.openlife.data.repo.ChannelItem
import life.openlife.data.repo.DEFAULT_CHANNEL_NAME
import life.openlife.ui.chrome.OpenLifeScaffold

@Composable
fun ChannelChatScreen(
    vm: ChatViewModel,
    onOpenDrawer: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val state by vm.ui.collectAsStateWithLifecycle()
    ChannelChatScreen(
        state = state,
        onDraftChange = vm::setDraft,
        onSend = vm::send,
        onSync = vm::syncNow,
        onOpenDrawer = onOpenDrawer,
        modifier = modifier,
    )
}

@Composable
fun ChannelChatScreen(
    state: ChatUiState,
    onDraftChange: (String) -> Unit,
    onSend: () -> Unit,
    onSync: () -> Unit,
    onOpenDrawer: () -> Unit,
    modifier: Modifier = Modifier,
) {
    ChannelChatScreen(
        channel = state.channel,
        messages = state.messages,
        draft = state.draft,
        sending = state.sending,
        hostReachable = state.hostReachable,
        syncing = state.syncing,
        error = state.error,
        onDraftChange = onDraftChange,
        onSend = onSend,
        onSync = onSync,
        onOpenDrawer = onOpenDrawer,
        modifier = modifier,
    )
}

@Composable
fun ChannelChatScreen(
    channel: ChannelItem,
    messages: List<ChatUiMessage>,
    draft: String,
    sending: Boolean,
    hostReachable: Boolean,
    syncing: Boolean,
    error: String?,
    onDraftChange: (String) -> Unit,
    onSend: () -> Unit,
    onSync: () -> Unit,
    onOpenDrawer: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val inbox = channel.isDefault || channel.name == DEFAULT_CHANNEL_NAME
    OpenLifeScaffold(
        title = channel.name,
        onOpenDrawer = onOpenDrawer,
        modifier = modifier.testTag(if (inbox) "use_chat" else "channel_chat"),
        actions = {
            val status = when {
                !hostReachable -> "Офлайн"
                syncing -> "Синхронізація…"
                else -> "Онлайн"
            }
            AssistChip(
                onClick = {},
                label = { Text(status) },
                leadingIcon = {
                    Icon(
                        if (hostReachable) Icons.Outlined.Sync else Icons.Outlined.CloudOff,
                        contentDescription = null,
                    )
                },
                modifier = Modifier.testTag("host_status"),
            )
            IconButton(onClick = onSync, modifier = Modifier.testTag("sync_button")) {
                Icon(Icons.Outlined.Sync, contentDescription = "Синхронізувати")
            }
        },
    ) { innerPadding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding),
        ) {
            channel.description?.let { summary ->
                Text(
                    text = summary,
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
                )
            }
            if (error != null) {
                Text(
                    text = error,
                    color = MaterialTheme.colorScheme.error,
                    style = MaterialTheme.typography.bodySmall,
                    modifier = Modifier.padding(horizontal = 16.dp),
                )
            }
            if (messages.isEmpty()) {
                Text(
                    text = if (inbox) {
                        "Це ваш основний чат з AI. Напишіть повідомлення — CRUD сутностей іде звідси."
                    } else {
                        "Це канал. Повідомлення лишаються в ньому. CRUD — з розмови."
                    },
                    style = MaterialTheme.typography.bodyMedium,
                    modifier = Modifier
                        .weight(1f)
                        .padding(16.dp)
                        .testTag("channel_empty"),
                )
            } else {
                LazyColumn(
                    modifier = Modifier
                        .weight(1f)
                        .fillMaxWidth()
                        .testTag("channel_messages"),
                    contentPadding = PaddingValues(16.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    items(messages, key = { it.clientId }) { message ->
                        MessageBubble(message)
                    }
                }
            }
            MessageComposer(
                value = draft,
                onValueChange = onDraftChange,
                onSend = onSend,
                enabled = !sending,
            )
        }
    }
}

@Composable
private fun MessageBubble(message: ChatUiMessage) {
    val isUser = message.role == ChatRole.User
    Row(Modifier.fillMaxWidth()) {
        if (isUser) Spacer(Modifier.weight(1f))
        Surface(
            shape = RoundedCornerShape(16.dp),
            color = if (isUser) {
                MaterialTheme.colorScheme.primaryContainer
            } else {
                MaterialTheme.colorScheme.surface
            },
            modifier = Modifier.testTag(
                if (isUser) "user_message" else "assistant_message",
            ),
        ) {
            Text(
                text = message.content,
                modifier = Modifier.padding(12.dp),
            )
        }
        if (!isUser) Spacer(Modifier.weight(1f))
    }
}
