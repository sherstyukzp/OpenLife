package life.openlife

import app.cash.paparazzi.DeviceConfig
import app.cash.paparazzi.Paparazzi
import life.openlife.data.repo.LocalTask
import life.openlife.ui.tasks.TasksScreen
import life.openlife.ui.tasks.TasksUiState
import life.openlife.ui.theme.OpenLifeTheme
import org.junit.Rule
import org.junit.Test

class ChatChromeScreenshotTest {
    @get:Rule
    val paparazzi = Paparazzi(
        deviceConfig = DeviceConfig.PIXEL_6,
        theme = "android:Theme.Material.Light.NoActionBar",
        showSystemUi = true,
    )

    @Test
    fun chatTopBarSitsBelowStatusBarWithNoTabsOrHome() {
        paparazzi.snapshot("chat-top-bar-below-status") {
            OpenLifeTheme {
                TasksScreen(
                    state = TasksUiState(
                        draft = "",
                        tasks = listOf(
                            LocalTask(
                                clientId = "demo-task",
                                title = "Купити молоко",
                                notes = null,
                                completedAt = null,
                                isInbox = true,
                                pending = true,
                                conflicted = false,
                                version = 1,
                                baseVersion = 0,
                                createdAt = "2026-12-28T21:00:00Z",
                                updatedAt = "2026-12-28T21:00:00Z",
                            ),
                        ),
                        hostReachable = false,
                        signedIn = true,
                    ),
                    onDraftChange = {},
                    onSend = {},
                    onToggle = {},
                    onSync = {},
                )
            }
        }
    }
}
