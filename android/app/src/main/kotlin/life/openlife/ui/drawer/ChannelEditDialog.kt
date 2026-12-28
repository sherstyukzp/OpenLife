package life.openlife.ui.drawer

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import life.openlife.data.repo.ChannelItem
import life.openlife.data.repo.DEFAULT_FOLDER_NAME

@Composable
fun ChannelEditDialog(
    channel: ChannelItem,
    folderName: String,
    onDismiss: () -> Unit,
    onSave: (name: String, folderName: String, description: String?) -> Unit,
    onDelete: () -> Unit,
) {
    var name by rememberSaveable(channel.id) { mutableStateOf(channel.name) }
    var folder by rememberSaveable(channel.id) {
        mutableStateOf(folderName.ifBlank { DEFAULT_FOLDER_NAME })
    }
    var description by rememberSaveable(channel.id) {
        mutableStateOf(channel.description.orEmpty())
    }
    var confirmDelete by rememberSaveable(channel.id) { mutableStateOf(false) }

    if (confirmDelete) {
        AlertDialog(
            onDismissRequest = { confirmDelete = false },
            title = { Text("Видалити канал?") },
            text = { Text("«${channel.name}» зникне з меню. Це лише на пристрої, поки не буде синхронізації каналів.") },
            confirmButton = {
                TextButton(
                    onClick = onDelete,
                    modifier = Modifier.testTag("confirm_delete_channel"),
                ) {
                    Text("Видалити")
                }
            },
            dismissButton = {
                TextButton(onClick = { confirmDelete = false }) {
                    Text("Скасувати")
                }
            },
        )
        return
    }

    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text("Редагувати канал") },
        text = {
            Column {
                OutlinedTextField(
                    value = name,
                    onValueChange = { name = it },
                    modifier = Modifier
                        .fillMaxWidth()
                        .testTag("edit_channel_name"),
                    singleLine = true,
                    label = { Text("Назва") },
                )
                Spacer(Modifier.height(8.dp))
                OutlinedTextField(
                    value = description,
                    onValueChange = { description = it },
                    modifier = Modifier
                        .fillMaxWidth()
                        .testTag("edit_channel_description"),
                    singleLine = true,
                    label = { Text("Опис") },
                )
                Spacer(Modifier.height(8.dp))
                OutlinedTextField(
                    value = folder,
                    onValueChange = { folder = it },
                    modifier = Modifier
                        .fillMaxWidth()
                        .testTag("edit_channel_folder"),
                    singleLine = true,
                    label = { Text("Тека") },
                )
            }
        },
        confirmButton = {
            TextButton(
                onClick = { onSave(name, folder, description.trim().ifEmpty { null }) },
                enabled = name.isNotBlank(),
                modifier = Modifier.testTag("save_channel"),
            ) {
                Text("Зберегти")
            }
        },
        dismissButton = {
            TextButton(
                onClick = { confirmDelete = true },
                modifier = Modifier.testTag("delete_channel"),
            ) {
                Text("Видалити")
            }
        },
    )
}
