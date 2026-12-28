package life.openlife

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import life.openlife.ui.OpenLifeRoot
import life.openlife.ui.theme.OpenLifeTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val app = application as OpenLifeApplication
        setContent {
            OpenLifeTheme {
                OpenLifeRoot(container = app.container)
            }
        }
    }

    override fun onResume() {
        super.onResume()
        val app = application as OpenLifeApplication
        app.container.syncEngine.syncWhenReachable()
    }
}
