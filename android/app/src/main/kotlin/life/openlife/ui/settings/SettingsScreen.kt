package life.openlife.ui.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import life.openlife.data.session.LlmMode
import life.openlife.data.session.LlmSettings
import life.openlife.data.session.OwnProviderKind
import life.openlife.data.session.labelUk
import life.openlife.ui.drawer.OpenDrawerButton

@Composable
fun SettingsScreen(
    vm: SettingsViewModel,
    onOpenDrawer: () -> Unit,
    onClose: (() -> Unit)? = null,
    modifier: Modifier = Modifier,
) {
    val state by vm.ui.collectAsStateWithLifecycle()
    SettingsScreen(
        state = state,
        onMode = vm::setMode,
        onKind = vm::setKind,
        onApiKey = vm::setApiKey,
        onBaseUrl = vm::setBaseUrl,
        onOpenDrawer = onOpenDrawer,
        onClose = onClose,
        modifier = modifier,
    )
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun SettingsScreen(
    state: LlmSettings,
    onMode: (LlmMode) -> Unit,
    onKind: (OwnProviderKind) -> Unit,
    onApiKey: (String) -> Unit,
    onBaseUrl: (String) -> Unit,
    onOpenDrawer: () -> Unit = {},
    onClose: (() -> Unit)? = null,
    modifier: Modifier = Modifier,
) {
    Surface(
        modifier = modifier.fillMaxSize(),
        color = MaterialTheme.colorScheme.background,
    ) {
    Column(modifier = Modifier.fillMaxSize()) {
        TopAppBar(
            title = { Text("Налаштування") },
            navigationIcon = {
                if (onClose != null) {
                    IconButton(
                        onClick = onClose,
                        modifier = Modifier.testTag("close_settings"),
                    ) {
                        Icon(Icons.Outlined.Close, contentDescription = "Закрити")
                    }
                } else {
                    OpenDrawerButton(onClick = onOpenDrawer)
                }
            },
        )
        Column(
            modifier = Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(
                "Один активний режим. Немає автоперемикання, якщо LAN або вендор недоступні.",
                style = MaterialTheme.typography.bodyMedium,
            )
            Column(Modifier.selectableGroup(), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                LlmMode.entries.forEach { mode ->
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .selectable(
                                selected = state.mode == mode,
                                onClick = { onMode(mode) },
                                role = Role.RadioButton,
                            )
                            .padding(vertical = 4.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        RadioButton(
                            selected = state.mode == mode,
                            onClick = null,
                        )
                        Column(Modifier.padding(start = 8.dp)) {
                            Text(mode.labelUk(), style = MaterialTheme.typography.titleMedium)
                            Text(modeHint(mode), style = MaterialTheme.typography.bodySmall)
                        }
                    }
                }
            }
            if (state.mode == LlmMode.OwnProvider) {
                Text("Ключ лишається на пристрої. Не їде в sync і не потрапляє в LAN .env.")
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OwnProviderKind.entries.forEach { kind ->
                        FilterChip(
                            selected = state.ownKind == kind,
                            onClick = { onKind(kind) },
                            label = { Text(kind.labelUk()) },
                        )
                    }
                }
                OutlinedTextField(
                    value = state.apiKey,
                    onValueChange = onApiKey,
                    modifier = Modifier.fillMaxWidth(),
                    label = { Text("API-ключ") },
                    singleLine = true,
                    visualTransformation = PasswordVisualTransformation(),
                )
                if (state.ownKind == OwnProviderKind.CompatibleUrl ||
                    state.ownKind == OwnProviderKind.OpenRouter
                ) {
                    OutlinedTextField(
                        value = state.baseUrl,
                        onValueChange = onBaseUrl,
                        modifier = Modifier.fillMaxWidth(),
                        label = { Text("Base URL") },
                        placeholder = { Text("https://openrouter.ai/api/v1") },
                        singleLine = true,
                    )
                }
            }
            if (state.mode == LlmMode.LanSidecar) {
                Text(
                    "Клієнт б’є в POST /v1/chat/completions того ж хоста, що й sync. Якщо sidecar мертвий — помилка, пікер не стрибає на on-device.",
                    style = MaterialTheme.typography.bodySmall,
                )
            }
            if (state.mode == LlmMode.OnDevice) {
                Text(
                    "Дефолт. Працює без Axum, з локальним SQLite. Ваги моделі — на телефоні.",
                    style = MaterialTheme.typography.bodySmall,
                )
            }
        }
    }
    }
}

private fun modeHint(mode: LlmMode): String = when (mode) {
    LlmMode.OnDevice -> "Офлайн. Модель на телефоні, Axum не викликається."
    LlmMode.LanSidecar -> "Лише коли дім або Tailscale reachable."
    LlmMode.OwnProvider -> "OpenRouter / OpenAI / Anthropic або свій URL. Ключ тут."
}
