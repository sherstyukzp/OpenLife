package life.openlife.ui.drawer

import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Bolt
import androidx.compose.material.icons.outlined.ChatBubbleOutline
import androidx.compose.material.icons.outlined.CheckCircle
import androidx.compose.material.icons.outlined.Layers
import androidx.compose.material.icons.outlined.Map
import androidx.compose.material.icons.outlined.Public
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import life.openlife.data.repo.ChannelIcon

fun ChannelIcon.toImageVector(): ImageVector = when (this) {
    ChannelIcon.Layers -> Icons.Outlined.Layers
    ChannelIcon.Check -> Icons.Outlined.CheckCircle
    ChannelIcon.Chat -> Icons.Outlined.ChatBubbleOutline
    ChannelIcon.Globe -> Icons.Outlined.Public
    ChannelIcon.Bolt -> Icons.Outlined.Bolt
    ChannelIcon.Map -> Icons.Outlined.Map
}

fun ChannelIcon.toTint(): Color = when (this) {
    ChannelIcon.Layers -> Color(0xFFC8C8C8)
    ChannelIcon.Check -> Color(0xFF3DDC84)
    ChannelIcon.Chat -> Color(0xFF8B7CF6)
    ChannelIcon.Globe -> Color(0xFFE879F9)
    ChannelIcon.Bolt -> Color(0xFFFBBF24)
    ChannelIcon.Map -> Color(0xFF38BDF8)
}
