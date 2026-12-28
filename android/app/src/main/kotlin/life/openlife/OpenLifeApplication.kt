package life.openlife

import android.app.Application
import life.openlife.di.AppContainer

class OpenLifeApplication : Application() {
    lateinit var container: AppContainer
        private set

    override fun onCreate() {
        super.onCreate()
        container = AppContainer(this)
        container.nsdDiscovery.start()
    }

    override fun onTerminate() {
        container.nsdDiscovery.stop()
        super.onTerminate()
    }
}
