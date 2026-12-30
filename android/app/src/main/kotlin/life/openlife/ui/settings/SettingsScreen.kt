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
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material3.Button
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import life.openlife.data.session.LlmMode
import life.openlife.data.session.LlmSettings
import life.openlife.data.session.OwnProviderKind
import life.openlife.data.session.labelUk
import life.openlife.ui.chrome.OpenLifeScaffold
import life.openlife.ui.connect.ServerUrlHints

@Composable
fun SettingsScreen(
    vm: SettingsViewModel,
    onOpenDrawer: () -> Unit,
    onClose: (() -> Unit)? = null,
    onOpenConnect: () -> Unit = {},
    signedIn: Boolean = true,
    modifier: Modifier = Modifier,
) {
    val state by vm.ui.collectAsStateWithLifecycle()
    SettingsScreen(
        state = state,
        signedIn = signedIn,
        onMode = vm::setMode,
        onKind = vm::setKind,
        onApiKey = vm::setApiKey,
        onBaseUrl = vm::setBaseUrl,
        onLanUrl = vm::setLanUrl,
        onTailscaleUrl = vm::setTailscaleUrl,
        onSignOut = vm::signOut,
        onOpenConnect = onOpenConnect,
        onRefreshModels = vm::refreshModels,
        onOpenDrawer = onOpenDrawer,
        onClose = onClose,
        modifier = modifier,
    )
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun SettingsScreen(
    state: SettingsUiState,
    signedIn: Boolean,
    onMode: (LlmMode) -> Unit,
    onKind: (OwnProviderKind) -> Unit,
    onApiKey: (String) -> Unit,
    onBaseUrl: (String) -> Unit,
    onLanUrl: (String) -> Unit,
    onTailscaleUrl: (String) -> Unit,
    onSignOut: () -> Unit,
    onOpenConnect: () -> Unit,
    onRefreshModels: () -> Unit = {},
    onOpenDrawer: () -> Unit = {},
    onClose: (() -> Unit)? = null,
    modifier: Modifier = Modifier,
) {
    val llm: LlmSettings = state.llm
    OpenLifeScaffold(
        title = "Налаштування",
        onOpenDrawer = if (onClose == null) onOpenDrawer else null,
        navigationIcon = onClose?.let { close ->
            {
                IconButton(
                    onClick = close,
                    modifier = Modifier.testTag("close_settings"),
                ) {
                    Icon(Icons.Outlined.Close, contentDescription = "Закрити")
                }
            }
        },
        modifier = modifier,
    ) { innerPadding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding)
                .verticalScroll(rememberScrollState())
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text("Обліковий запис", style = MaterialTheme.typography.titleMedium)
            if (signedIn) {
                Text(
                    "Увійшли на домашній сервер. Синхронізація доступна, коли хост reachable.",
                    style = MaterialTheme.typography.bodySmall,
                )
                OutlinedButton(
                    onClick = onSignOut,
                    modifier = Modifier
                        .fillMaxWidth()
                        .testTag("sign_out"),
                ) {
                    Text("Вийти")
                }
            } else {
                Text(
                    "Локальний режим. Увійдіть або зареєструйтесь, щоб синхронізувати з сервером.",
                    style = MaterialTheme.typography.bodySmall,
                )
                Button(
                    onClick = onOpenConnect,
                    modifier = Modifier
                        .fillMaxWidth()
                        .testTag("open_account_connect"),
                ) {
                    Text("Увійти або зареєструватися")
                }
            }
            Text("Сервер", style = MaterialTheme.typography.titleMedium)
            OutlinedTextField(
                value = state.lanUrl,
                onValueChange = onLanUrl,
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag("settings_server_url"),
                label = { Text("Адреса в Wi‑Fi / LAN") },
                placeholder = { Text(ServerUrlHints.LAN_PLACEHOLDER) },
                supportingText = { Text(ServerUrlHints.lanSupportingText) },
                singleLine = true,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri),
            )
            OutlinedTextField(
                value = state.tailscaleUrl,
                onValueChange = onTailscaleUrl,
                modifier = Modifier.fillMaxWidth(),
                label = { Text("Tailscale URL") },
                placeholder = { Text(ServerUrlHints.TAILSCALE_PLACEHOLDER) },
                singleLine = true,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri),
            )
            Text("Моделі", style = MaterialTheme.typography.titleMedium)
            if (state.installedModels.isEmpty()) {
                Text(
                    "Голосова й командна моделі ще не завантажені",
                    style = MaterialTheme.typography.bodySmall,
                )
            } else {
                state.installedModels.forEach { item ->
                    Text(
                        "${item.kind}: ${item.version}",
                        style = MaterialTheme.typography.bodyMedium,
                    )
                }
            }
            state.modelMessage?.let { Text(it, style = MaterialTheme.typography.bodySmall) }
            OutlinedButton(
                onClick = onRefreshModels,
                enabled = !state.modelsPulling,
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag("refresh_models"),
            ) {
                Text(if (state.modelsPulling) "Завантаження…" else "Оновити з сервера")
            }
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
                                selected = llm.mode == mode,
                                onClick = { onMode(mode) },
                                role = Role.RadioButton,
                            )
                            .padding(vertical = 4.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        RadioButton(
                            selected = llm.mode == mode,
                            onClick = null,
                        )
                        Column(Modifier.padding(start = 8.dp)) {
                            Text(mode.labelUk(), style = MaterialTheme.typography.titleMedium)
                            Text(modeHint(mode), style = MaterialTheme.typography.bodySmall)
                        }
                    }
                }
            }
            if (llm.mode == LlmMode.OwnProvider) {
                Text("Ключ лишається на пристрої. Не їде в sync і не потрапляє в LAN .env.")
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OwnProviderKind.entries.forEach { kind ->
                        FilterChip(
                            selected = llm.ownKind == kind,
                            onClick = { onKind(kind) },
                            label = { Text(kind.labelUk()) },
                        )
                    }
                }
                OutlinedTextField(
                    value = llm.apiKey,
                    onValueChange = onApiKey,
                    modifier = Modifier.fillMaxWidth(),
                    label = { Text("API-ключ") },
                    singleLine = true,
                    visualTransformation = PasswordVisualTransformation(),
                )
                if (llm.ownKind == OwnProviderKind.CompatibleUrl ||
                    llm.ownKind == OwnProviderKind.OpenRouter
                ) {
                    OutlinedTextField(
                        value = llm.baseUrl,
                        onValueChange = onBaseUrl,
                        modifier = Modifier.fillMaxWidth(),
                        label = { Text("Base URL") },
                        placeholder = { Text("https://openrouter.ai/api/v1") },
                        singleLine = true,
                    )
                }
            }
            if (llm.mode == LlmMode.LanSidecar) {
                Text(
                    "Сервер лише зберігає ключ (GET/PUT /v1/ai/key). Інференс на телефоні. OpenLife LLM не запускає.",
                    style = MaterialTheme.typography.bodySmall,
                )
            }
            if (llm.mode == LlmMode.OnDevice) {
                Text(
                    "Дефолт. Без ваг моделі — заглушка на пристрої. Axum інференс не викликається.",
                    style = MaterialTheme.typography.bodySmall,
                )
            }
        }
    }
}

private fun modeHint(mode: LlmMode): String = when (mode) {
    LlmMode.OnDevice -> "Офлайн. Модель на телефоні, Axum не викликається."
    LlmMode.LanSidecar -> "Ключ з LAN. Інференс на телефоні."
    LlmMode.OwnProvider -> "OpenRouter / OpenAI / Anthropic або свій URL. Ключ тут."
}
