package life.openlife.ui.connect

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import life.openlife.ui.chrome.OpenLifeScaffold

enum class AuthTab {
    Login,
    Register,
    Pair,
}

fun AuthTab.labelUk(): String = when (this) {
    AuthTab.Login -> "Вхід"
    AuthTab.Register -> "Реєстрація"
    AuthTab.Pair -> "Пристрій"
}

fun AuthTab.actionUk(): String = when (this) {
    AuthTab.Login -> "Увійти"
    AuthTab.Register -> "Зареєструватися"
    AuthTab.Pair -> "Підключити пристрій"
}

@Composable
fun ConnectScreen(
    vm: ConnectViewModel,
    modifier: Modifier = Modifier,
    showOfflineEntry: Boolean = true,
    onDismiss: (() -> Unit)? = null,
) {
    val state by vm.ui.collectAsStateWithLifecycle()
    var authTab by rememberSaveable { mutableStateOf(AuthTab.Login) }
    ConnectScreen(
        state = state,
        authTab = authTab,
        onAuthTab = { authTab = it },
        onServerUrl = vm::setLanUrl,
        onTailscaleUrl = vm::setTailscaleUrl,
        onEmail = vm::setEmail,
        onPassword = vm::setPassword,
        onPairCode = vm::setPairCode,
        onDisplayName = vm::setDeviceName,
        onSubmit = {
            when (authTab) {
                AuthTab.Login -> vm.login()
                AuthTab.Register -> vm.register()
                AuthTab.Pair -> vm.pair()
            }
        },
        onWorkOffline = if (showOfflineEntry) vm::enterOfflineMode else null,
        onDismiss = onDismiss,
        modifier = modifier,
    )
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ConnectScreen(
    state: ConnectUiState,
    authTab: AuthTab,
    onAuthTab: (AuthTab) -> Unit,
    onServerUrl: (String) -> Unit,
    onTailscaleUrl: (String) -> Unit,
    onEmail: (String) -> Unit,
    onPassword: (String) -> Unit,
    onPairCode: (String) -> Unit,
    onDisplayName: (String) -> Unit,
    onSubmit: () -> Unit,
    onWorkOffline: (() -> Unit)?,
    onDismiss: (() -> Unit)? = null,
    modifier: Modifier = Modifier,
) {
    OpenLifeScaffold(
        title = if (onDismiss == null) "OpenLife" else "Обліковий запис",
        modifier = modifier.testTag("first_run"),
        navigationIcon = onDismiss?.let { dismiss ->
            {
                IconButton(onClick = dismiss, modifier = Modifier.testTag("close_connect")) {
                    Icon(Icons.Outlined.Close, contentDescription = "Закрити")
                }
            }
        },
    ) { innerPadding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding)
                .verticalScroll(rememberScrollState())
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            if (onDismiss == null) {
                Text(
                    "Вітаємо в OpenLife",
                    style = MaterialTheme.typography.headlineSmall,
                    fontWeight = FontWeight.SemiBold,
                )
                Text(
                    "Підключіть домашній сервер для синхронізації або працюйте локально на пристрої.",
                    style = MaterialTheme.typography.bodyMedium,
                )
            }
            Text("Сервер", style = MaterialTheme.typography.titleMedium)
            OutlinedTextField(
                value = state.lanUrl,
                onValueChange = onServerUrl,
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag("server_url"),
                label = { Text("Адреса в Wi‑Fi / LAN") },
                placeholder = { Text(ServerUrlHints.LAN_PLACEHOLDER) },
                supportingText = { Text(ServerUrlHints.lanSupportingText) },
                singleLine = true,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri),
            )
            OutlinedTextField(
                value = state.tailscaleUrl,
                onValueChange = onTailscaleUrl,
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag("tailscale_url"),
                label = { Text("Tailscale (необовʼязково)") },
                placeholder = { Text(ServerUrlHints.TAILSCALE_PLACEHOLDER) },
                supportingText = { Text("MagicDNS, той самий /v1 API.") },
                singleLine = true,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri),
            )
            Text("Обліковий запис", style = MaterialTheme.typography.titleMedium)
            SingleChoiceSegmentedButtonRow(
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag("auth_tabs"),
            ) {
                AuthTab.entries.forEachIndexed { index, tab ->
                    SegmentedButton(
                        selected = authTab == tab,
                        onClick = { onAuthTab(tab) },
                        shape = SegmentedButtonDefaults.itemShape(
                            index = index,
                            count = AuthTab.entries.size,
                        ),
                        modifier = Modifier.testTag("auth_tab_${tab.name.lowercase()}"),
                        label = { Text(tab.labelUk()) },
                    )
                }
            }
            when (authTab) {
                AuthTab.Login -> LoginFields(
                    state = state,
                    onEmail = onEmail,
                    onPassword = onPassword,
                )
                AuthTab.Register -> RegisterFields(
                    state = state,
                    onDisplayName = onDisplayName,
                    onEmail = onEmail,
                    onPassword = onPassword,
                )
                AuthTab.Pair -> PairFields(
                    state = state,
                    onPairCode = onPairCode,
                )
            }
            Button(
                onClick = onSubmit,
                enabled = !state.busy,
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag("auth_submit"),
            ) {
                Text(authTab.actionUk())
            }
            state.message?.let {
                Text(it, style = MaterialTheme.typography.bodySmall)
            }
            if (onWorkOffline != null) {
                OutlinedButton(
                    onClick = onWorkOffline,
                    modifier = Modifier
                        .fillMaxWidth()
                        .testTag("work_offline"),
                ) {
                    Text("Працювати офлайн")
                }
                Text(
                    "Записи лишаються на пристрої. Синхронізація — коли сервер доступний.",
                    style = MaterialTheme.typography.bodySmall,
                )
            }
        }
    }
}

@Composable
private fun LoginFields(
    state: ConnectUiState,
    onEmail: (String) -> Unit,
    onPassword: (String) -> Unit,
) {
    OutlinedTextField(
        value = state.email,
        onValueChange = onEmail,
        modifier = Modifier.fillMaxWidth(),
        label = { Text("Email") },
        singleLine = true,
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Email),
    )
    OutlinedTextField(
        value = state.password,
        onValueChange = onPassword,
        modifier = Modifier.fillMaxWidth(),
        label = { Text("Пароль") },
        singleLine = true,
        visualTransformation = PasswordVisualTransformation(),
    )
}

@Composable
private fun RegisterFields(
    state: ConnectUiState,
    onDisplayName: (String) -> Unit,
    onEmail: (String) -> Unit,
    onPassword: (String) -> Unit,
) {
    OutlinedTextField(
        value = state.deviceName,
        onValueChange = onDisplayName,
        modifier = Modifier.fillMaxWidth(),
        label = { Text("Імʼя") },
        singleLine = true,
    )
    OutlinedTextField(
        value = state.email,
        onValueChange = onEmail,
        modifier = Modifier.fillMaxWidth(),
        label = { Text("Email") },
        singleLine = true,
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Email),
    )
    OutlinedTextField(
        value = state.password,
        onValueChange = onPassword,
        modifier = Modifier.fillMaxWidth(),
        label = { Text("Пароль") },
        singleLine = true,
        visualTransformation = PasswordVisualTransformation(),
    )
}

@Composable
private fun PairFields(
    state: ConnectUiState,
    onPairCode: (String) -> Unit,
) {
    Text(
        "Другий пристрій того ж користувача — код pairing з CLI на Mac.",
        style = MaterialTheme.typography.bodySmall,
    )
    OutlinedTextField(
        value = state.pairCode,
        onValueChange = onPairCode,
        modifier = Modifier.fillMaxWidth(),
        label = { Text("Код pairing") },
        singleLine = true,
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
    )
}