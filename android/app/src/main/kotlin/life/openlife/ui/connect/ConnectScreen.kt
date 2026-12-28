package life.openlife.ui.connect

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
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
) {
    val state by vm.ui.collectAsStateWithLifecycle()
    var authTab by rememberSaveable { mutableStateOf(AuthTab.Login) }
    ConnectScreen(
        state = state,
        authTab = authTab,
        onAuthTab = { authTab = it },
        onServerUrl = vm::setLanUrl,
        onEmail = vm::setEmail,
        onPassword = vm::setPassword,
        onPairCode = vm::setPairCode,
        onInviteCode = vm::setInviteCode,
        onDisplayName = vm::setDeviceName,
        onSubmit = {
            when (authTab) {
                AuthTab.Login -> vm.login()
                AuthTab.Register -> vm.register()
                AuthTab.Pair -> vm.pair()
            }
        },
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
    onEmail: (String) -> Unit,
    onPassword: (String) -> Unit,
    onPairCode: (String) -> Unit,
    onInviteCode: (String) -> Unit,
    onDisplayName: (String) -> Unit,
    onSubmit: () -> Unit,
    modifier: Modifier = Modifier,
) {
    OpenLifeScaffold(
        title = "OpenLife",
        modifier = modifier.testTag("first_run"),
    ) { innerPadding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding)
                .verticalScroll(rememberScrollState())
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(
                "Увійдіть або зареєструйтесь на домашньому сервері.",
                style = MaterialTheme.typography.bodyMedium,
            )
            OutlinedTextField(
                value = state.lanUrl,
                onValueChange = onServerUrl,
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag("server_url"),
                label = { Text("Адреса сервера") },
                placeholder = { Text(EMULATOR_SERVER_HINT) },
                supportingText = { Text("На емуляторі: $EMULATOR_SERVER_HINT") },
                singleLine = true,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri),
            )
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
                    onInviteCode = onInviteCode,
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
    onInviteCode: (String) -> Unit,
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
    OutlinedTextField(
        value = state.inviteCode,
        onValueChange = onInviteCode,
        modifier = Modifier
            .fillMaxWidth()
            .testTag("invite_code"),
        label = { Text("Код запрошення") },
        placeholder = { Text("Порожньо для першого користувача") },
        singleLine = true,
    )
}

@Composable
private fun PairFields(
    state: ConnectUiState,
    onPairCode: (String) -> Unit,
) {
    Text(
        "Другий пристрій того ж користувача — код pairing, не запрошення.",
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

const val EMULATOR_SERVER_HINT = "http://10.0.2.2:8787"
