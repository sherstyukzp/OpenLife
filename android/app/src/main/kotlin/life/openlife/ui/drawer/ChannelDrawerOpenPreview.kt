package life.openlife.ui.drawer

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import life.openlife.data.repo.DrawerUiState

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ChannelDrawerOpenPreview(
    state: DrawerUiState,
    modifier: Modifier = Modifier,
) {
    Box(modifier.fillMaxSize().testTag("drawer_open_preview")) {
        Column(Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background)) {
            TopAppBar(
                title = { Text("Задачі") },
                navigationIcon = { OpenDrawerButton(onClick = {}) },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = MaterialTheme.colorScheme.background,
                ),
            )
        }
        Box(
            Modifier
                .fillMaxSize()
                .background(Color.Black.copy(alpha = 0.45f)),
        )
        Row(Modifier.fillMaxSize()) {
            ChannelDrawerContent(
                state = state,
                onSelectChannel = {},
                onToggleFolder = {},
                onNewChannel = {},
                onNewChannelInFolder = {},
                onEditChannel = {},
                onSettings = {},
                modifier = Modifier
                    .fillMaxHeight()
                    .fillMaxWidth(0.86f)
                    .testTag("channel_drawer"),
            )
            Box(Modifier.weight(1f))
        }
    }
}
