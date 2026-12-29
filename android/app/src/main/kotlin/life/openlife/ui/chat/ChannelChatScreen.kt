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
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import life.openlife.data.repo.ChannelItem
import life.openlife.data.repo.ChannelMessage
import life.openlife.data.repo.ChatRole
import life.openlife.ui.chrome.OpenLifeScaffold

@Composable
fun ChannelChatScreen(
    channel: ChannelItem,
    vm: ChannelChatViewModel,
    onOpenDrawer: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val state by vm.ui.collectAsStateWithLifecycle()
    ChannelChatScreen(
        channel = channel,
        messages = state.messages,
        draft = state.draft,
        onDraftChange = vm::setDraft,
        onSend = vm::send,
        onOpenDrawer = onOpenDrawer,
        modifier = modifier,
    )
}

@Composable
fun ChannelChatScreen(
    channel: ChannelItem,
    messages: List<ChannelMessage>,
    draft: String,
    onDraftChange: (String) -> Unit,
    onSend: () -> Unit,
    onOpenDrawer: () -> Unit,
    modifier: Modifier = Modifier,
) {
    OpenLifeScaffold(
        title = channel.name,
        onOpenDrawer = onOpenDrawer,
        modifier = modifier.testTag(if (channel.isDefault) "use_chat" else "channel_chat"),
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
            if (messages.isEmpty()) {
                Text(
                    text = emptyCopy(channel.isDefault),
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
                        TranscriptRow(message)
                    }
                }
            }
            MessageComposer(
                value = draft,
                onValueChange = onDraftChange,
                onSend = onSend,
            )
        }
    }
}

@Composable
private fun TranscriptRow(message: ChannelMessage) {
    val bubble = Surface(
        shape = RoundedCornerShape(16.dp),
        color = when (message.role) {
            ChatRole.User -> MaterialTheme.colorScheme.primaryContainer
            ChatRole.Assistant -> MaterialTheme.colorScheme.surfaceVariant
        },
        modifier = Modifier.testTag("channel_message_${message.body}"),
    ) {
        Text(
            text = message.body,
            modifier = Modifier.padding(12.dp),
        )
    }
    Row(Modifier.fillMaxWidth()) {
        when (message.role) {
            ChatRole.Assistant -> {
                bubble
                Spacer(Modifier.weight(1f))
            }
            ChatRole.User -> {
                Spacer(Modifier.weight(1f))
                bubble
            }
        }
    }
}

private fun emptyCopy(inbox: Boolean): String {
    return if (inbox) {
        "Це ваш основний чат. Повідомлення лишаються в «Усе»."
    } else {
        "Це канал. Повідомлення лишаються лише тут."
    }
}
