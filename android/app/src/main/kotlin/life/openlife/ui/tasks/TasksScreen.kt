package life.openlife.ui.tasks

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.CloudOff
import androidx.compose.material.icons.outlined.Sync
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Checkbox
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import life.openlife.data.repo.DEFAULT_CHANNEL_NAME
import life.openlife.data.repo.LocalTask
import life.openlife.ui.chat.MessageComposer
import life.openlife.ui.drawer.OpenDrawerButton

@Composable
fun TasksScreen(
    vm: TasksViewModel,
    onOpenDrawer: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val state by vm.ui.collectAsStateWithLifecycle()
    TasksScreen(
        state = state,
        onDraftChange = vm::setDraft,
        onSend = vm::addDraft,
        onToggle = vm::toggleComplete,
        onSync = vm::syncNow,
        onOpenDrawer = onOpenDrawer,
        modifier = modifier,
    )
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TasksScreen(
    state: TasksUiState,
    onDraftChange: (String) -> Unit,
    onSend: () -> Unit,
    onToggle: (LocalTask) -> Unit,
    onSync: () -> Unit,
    onOpenDrawer: () -> Unit = {},
    modifier: Modifier = Modifier,
) {
    Surface(
        modifier = modifier.fillMaxSize(),
        color = MaterialTheme.colorScheme.background,
    ) {
        Column(modifier = Modifier.fillMaxSize().testTag("use_chat")) {
            TopAppBar(
                title = { Text(DEFAULT_CHANNEL_NAME) },
                navigationIcon = { OpenDrawerButton(onClick = onOpenDrawer) },
                actions = {
                    val status = when {
                        !state.hostReachable -> "Офлайн"
                        state.syncing -> "Синхронізація…"
                        else -> "Онлайн"
                    }
                    AssistChip(
                        onClick = {},
                        label = { Text(status) },
                        leadingIcon = {
                            Icon(
                                if (state.hostReachable) Icons.Outlined.Sync else Icons.Outlined.CloudOff,
                                contentDescription = null,
                            )
                        },
                        modifier = Modifier.testTag("host_status"),
                    )
                    IconButton(onClick = onSync, modifier = Modifier.testTag("sync_button")) {
                        Icon(Icons.Outlined.Sync, contentDescription = "Синхронізувати")
                    }
                },
            )
            if (state.message != null) {
                Text(
                    text = state.message,
                    color = MaterialTheme.colorScheme.error,
                    style = MaterialTheme.typography.bodySmall,
                    modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
                )
            }
            if (state.tasks.isEmpty()) {
                Text(
                    text = "Напишіть у поле внизу — задача з’явиться тут і поїде на дім, коли хост reachable.",
                    style = MaterialTheme.typography.bodyMedium,
                    modifier = Modifier
                        .weight(1f)
                        .padding(16.dp),
                )
            } else {
                LazyColumn(
                    modifier = Modifier
                        .weight(1f)
                        .fillMaxSize()
                        .testTag("task_list"),
                    contentPadding = PaddingValues(16.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    items(state.tasks, key = { it.clientId }) { task ->
                        TaskRow(task = task, onToggle = { onToggle(task) })
                    }
                }
            }
            MessageComposer(
                value = state.draft,
                onValueChange = onDraftChange,
                onSend = onSend,
            )
        }
    }
}

@Composable
private fun TaskRow(
    task: LocalTask,
    onToggle: () -> Unit,
) {
    Surface(
        shape = MaterialTheme.shapes.medium,
        tonalElevation = 1.dp,
        modifier = Modifier
            .fillMaxWidth()
            .testTag("task_row_${task.title}"),
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Checkbox(
                checked = task.completedAt != null,
                onCheckedChange = { onToggle() },
            )
            Column(Modifier.weight(1f)) {
                Text(
                    text = task.title,
                    style = MaterialTheme.typography.bodyLarge,
                    textDecoration = if (task.completedAt != null) {
                        TextDecoration.LineThrough
                    } else {
                        null
                    },
                )
                val badges = buildList {
                    if (task.pending) add("очікує sync")
                    if (task.conflicted) add("конфлікт")
                    if (task.isInbox) add("inbox")
                }
                if (badges.isNotEmpty()) {
                    Text(
                        text = badges.joinToString(" · "),
                        style = MaterialTheme.typography.labelSmall,
                        color = MaterialTheme.colorScheme.primary,
                    )
                }
            }
        }
    }
    Spacer(Modifier.height(0.dp))
}
