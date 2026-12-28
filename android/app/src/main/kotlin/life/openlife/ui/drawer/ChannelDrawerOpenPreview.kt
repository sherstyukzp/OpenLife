package life.openlife.ui.drawer

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import life.openlife.data.repo.DEFAULT_CHANNEL_NAME
import life.openlife.data.repo.DrawerUiState
import life.openlife.ui.chrome.OpenLifeScaffold

@Composable
fun ChannelDrawerOpenPreview(
    state: DrawerUiState,
    modifier: Modifier = Modifier,
) {
    Box(modifier.fillMaxSize().testTag("drawer_open_preview")) {
        OpenLifeScaffold(
            title = DEFAULT_CHANNEL_NAME,
            onOpenDrawer = {},
        ) { _ ->
            Column(Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background)) {}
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
