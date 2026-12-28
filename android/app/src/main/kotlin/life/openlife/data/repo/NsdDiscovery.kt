package life.openlife.data.repo

import android.content.Context
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.util.Log
import life.openlife.data.session.SessionStore

class NsdDiscovery(
    context: Context,
    private val session: SessionStore,
) {
    private val manager = context.getSystemService(Context.NSD_SERVICE) as NsdManager
    private var started = false

    private val listener = object : NsdManager.DiscoveryListener {
        override fun onDiscoveryStarted(serviceType: String) = Unit
        override fun onDiscoveryStopped(serviceType: String) = Unit
        override fun onStartDiscoveryFailed(serviceType: String, errorCode: Int) {
            Log.w(TAG, "mDNS start failed: $errorCode")
        }
        override fun onStopDiscoveryFailed(serviceType: String, errorCode: Int) = Unit
        override fun onServiceLost(serviceInfo: NsdServiceInfo) = Unit
        override fun onServiceFound(serviceInfo: NsdServiceInfo) {
            if (!serviceInfo.serviceType.contains("openlife")) return
            manager.resolveService(
                serviceInfo,
                object : NsdManager.ResolveListener {
                    override fun onResolveFailed(serviceInfo: NsdServiceInfo, errorCode: Int) = Unit
                    override fun onServiceResolved(info: NsdServiceInfo) {
                        val host = info.host?.hostAddress ?: return
                        val port = if (info.port > 0) info.port else 8787
                        session.setLanUrl("http://$host:$port")
                    }
                },
            )
        }
    }

    fun start() {
        if (started) return
        started = true
        runCatching {
            manager.discoverServices(SERVICE_TYPE, NsdManager.PROTOCOL_DNS_SD, listener)
        }
    }

    fun stop() {
        if (!started) return
        started = false
        runCatching { manager.stopServiceDiscovery(listener) }
    }

    companion object {
        private const val TAG = "OpenLifeNsd"
        private const val SERVICE_TYPE = "_openlife._tcp."
    }
}
