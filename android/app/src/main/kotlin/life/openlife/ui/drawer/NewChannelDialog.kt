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
import life.openlife.data.repo.DEFAULT_FOLDER_NAME

@Composable
fun NewChannelDialog(
    folderName: String,
    onDismiss: () -> Unit,
    onConfirm: (name: String, folderName: String) -> Unit,
) {
    var name by rememberSaveable { mutableStateOf("") }
    var folder by rememberSaveable { mutableStateOf(folderName.ifBlank { DEFAULT_FOLDER_NAME }) }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text("Новий канал") },
        text = {
            Column {
                OutlinedTextField(
                    value = name,
                    onValueChange = { name = it },
                    modifier = Modifier
                        .fillMaxWidth()
                        .testTag("new_channel_name"),
                    singleLine = true,
                    label = { Text("Назва") },
                )
                Spacer(Modifier.height(8.dp))
                OutlinedTextField(
                    value = folder,
                    onValueChange = { folder = it },
                    modifier = Modifier
                        .fillMaxWidth()
                        .testTag("new_channel_folder"),
                    singleLine = true,
                    label = { Text("Тека") },
                )
            }
        },
        confirmButton = {
            TextButton(
                onClick = { onConfirm(name, folder) },
                enabled = name.isNotBlank(),
                modifier = Modifier.testTag("new_channel_confirm"),
            ) {
                Text("Створити")
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text("Скасувати") }
        },
    )
}
