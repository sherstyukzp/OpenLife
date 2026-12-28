package life.openlife.ui.connect

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import life.openlife.ui.drawer.OpenDrawerButton

@Composable
fun ConnectScreen(
    vm: ConnectViewModel,
    onOpenDrawer: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val state by vm.ui.collectAsStateWithLifecycle()
    ConnectScreen(
        state = state,
        onLanUrl = vm::setLanUrl,
        onTailscaleUrl = vm::setTailscaleUrl,
        onEmail = vm::setEmail,
        onPassword = vm::setPassword,
        onPairCode = vm::setPairCode,
        onInviteCode = vm::setInviteCode,
        onDeviceName = vm::setDeviceName,
        onProbe = vm::probe,
        onRegister = vm::register,
        onLogin = vm::login,
        onPair = vm::pair,
        onSignOut = vm::signOut,
        onOpenDrawer = onOpenDrawer,
        modifier = modifier,
    )
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ConnectScreen(
    state: ConnectUiState,
    onLanUrl: (String) -> Unit,
    onTailscaleUrl: (String) -> Unit,
    onEmail: (String) -> Unit,
    onPassword: (String) -> Unit,
    onPairCode: (String) -> Unit,
    onInviteCode: (String) -> Unit,
    onDeviceName: (String) -> Unit,
    onProbe: () -> Unit,
    onRegister: () -> Unit,
    onLogin: () -> Unit,
    onPair: () -> Unit,
    onSignOut: () -> Unit,
    onOpenDrawer: () -> Unit = {},
    modifier: Modifier = Modifier,
) {
    Surface(
        modifier = modifier.fillMaxSize(),
        color = MaterialTheme.colorScheme.background,
    ) {
    Column(modifier = Modifier.fillMaxSize()) {
        TopAppBar(
            title = { Text("Дім") },
            navigationIcon = { OpenDrawerButton(onClick = onOpenDrawer) },
        )
        Column(
            modifier = Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(
                "Локальний SQLite — джерело правди, поки хост не reachable. LAN і Tailscale — той самий /v1.",
                style = MaterialTheme.typography.bodyMedium,
            )
            OutlinedTextField(
                value = state.lanUrl,
                onValueChange = onLanUrl,
                modifier = Modifier.fillMaxWidth(),
                label = { Text("LAN URL") },
                singleLine = true,
            )
            OutlinedTextField(
                value = state.tailscaleUrl,
                onValueChange = onTailscaleUrl,
                modifier = Modifier.fillMaxWidth(),
                label = { Text("Tailscale URL") },
                placeholder = { Text("http://openlife.tailnet.ts.net:8787") },
                singleLine = true,
            )
            OutlinedTextField(
                value = state.deviceName,
                onValueChange = onDeviceName,
                modifier = Modifier.fillMaxWidth(),
                label = { Text("Назва пристрою") },
                singleLine = true,
            )
            Text(
                if (state.reachable) "Хост reachable" else "Хост недоступний — працюємо офлайн",
                color = if (state.reachable) {
                    MaterialTheme.colorScheme.primary
                } else {
                    MaterialTheme.colorScheme.error
                },
            )
            OutlinedButton(onClick = onProbe, enabled = !state.busy, modifier = Modifier.fillMaxWidth()) {
                Text("Перевірити /health")
            }
            if (state.signedIn) {
                Text("Сесія активна. Другий пристрій того ж user — pairing, не invite.")
                OutlinedButton(onClick = onSignOut, modifier = Modifier.fillMaxWidth()) {
                    Text("Вийти")
                }
            } else {
                OutlinedTextField(
                    value = state.email,
                    onValueChange = onEmail,
                    modifier = Modifier.fillMaxWidth(),
                    label = { Text("Email") },
                    singleLine = true,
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
                    placeholder = { Text("Лише для наступних користувачів") },
                    singleLine = true,
                )
                Text(
                    "Перший адміністратор реєструється без коду. Наступні — з invite від адміна.",
                    style = MaterialTheme.typography.bodySmall,
                )
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Button(onClick = onRegister, enabled = !state.busy, modifier = Modifier.weight(1f)) {
                        Text("Створити дім")
                    }
                    OutlinedButton(onClick = onLogin, enabled = !state.busy, modifier = Modifier.weight(1f)) {
                        Text("Увійти")
                    }
                }
                OutlinedTextField(
                    value = state.pairCode,
                    onValueChange = onPairCode,
                    modifier = Modifier.fillMaxWidth(),
                    label = { Text("Код pairing") },
                    singleLine = true,
                )
                OutlinedButton(onClick = onPair, enabled = !state.busy, modifier = Modifier.fillMaxWidth()) {
                    Text("Підключити пристрій")
                }
            }
            state.message?.let {
                Text(it, style = MaterialTheme.typography.bodySmall)
            }
        }
    }
    }
}
