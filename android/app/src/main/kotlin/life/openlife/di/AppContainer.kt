package life.openlife.di

import android.content.Context
import androidx.room.Room
import life.openlife.data.local.OpenLifeDatabase
import life.openlife.data.remote.OpenLifeClient
import life.openlife.data.remote.TokenAuthenticator
import life.openlife.data.chat.ChatEngine
import life.openlife.data.nlu.NluEngine
import life.openlife.data.chat.ChatProvider
import life.openlife.data.repo.ChannelRepository
import life.openlife.data.repo.HostProbe
import life.openlife.data.repo.MessageRepository
import life.openlife.data.repo.ModelStore
import life.openlife.data.repo.NsdDiscovery
import life.openlife.data.repo.EntityRepository
import life.openlife.data.repo.SyncEngine
import life.openlife.data.repo.TaskRepository
import life.openlife.data.session.SessionStore
import kotlinx.serialization.json.Json
import okhttp3.OkHttpClient
import java.util.concurrent.TimeUnit

class AppContainer(context: Context) {
    val json: Json = Json {
        ignoreUnknownKeys = true
        encodeDefaults = true
        explicitNulls = false
    }

    private val refreshHttp: OkHttpClient = OkHttpClient.Builder()
        .connectTimeout(4, TimeUnit.SECONDS)
        .readTimeout(20, TimeUnit.SECONDS)
        .writeTimeout(20, TimeUnit.SECONDS)
        .build()

    val session: SessionStore = SessionStore(context.applicationContext)

    val http: OkHttpClient = OkHttpClient.Builder()
        .connectTimeout(4, TimeUnit.SECONDS)
        .readTimeout(20, TimeUnit.SECONDS)
        .writeTimeout(20, TimeUnit.SECONDS)
        .authenticator(TokenAuthenticator(session, json, refreshHttp))
        .build()

    val db: OpenLifeDatabase = Room.databaseBuilder(
        context.applicationContext,
        OpenLifeDatabase::class.java,
        "openlife.db",
    ).fallbackToDestructiveMigration().build()

    val client: OpenLifeClient = OpenLifeClient(json, http)

    val hostProbe: HostProbe = HostProbe(client, session)

    val taskRepository: TaskRepository = TaskRepository(
        taskDao = db.taskDao(),
        mutationDao = db.mutationDao(),
        json = json,
    )

    val entityRepository: EntityRepository = EntityRepository(
        dao = db.lifeEntityDao(),
        mutationDao = db.mutationDao(),
        tasks = taskRepository,
        json = json,
    )

    val channelRepository: ChannelRepository = ChannelRepository(
        folderDao = db.channelFolderDao(),
        channelDao = db.channelDao(),
    )

    val messageRepository: MessageRepository = MessageRepository(
        messageDao = db.channelMessageDao(),
        mutationDao = db.mutationDao(),
    )

    val nluEngine: NluEngine = NluEngine(
        modelsRoot = context.applicationContext.filesDir.resolve("models"),
        json = json,
    )

    val modelStore: ModelStore = ModelStore(
        root = context.applicationContext.filesDir.resolve("models"),
        json = json,
        client = client,
        onInstalled = { nluEngine.invalidate() },
    )

    val chatEngine: ChatEngine = ChatEngine(
        provider = ChatProvider(http, json),
        client = client,
        nlu = nluEngine,
    )

    val syncEngine: SyncEngine = SyncEngine(
        session = session,
        client = client,
        hostProbe = hostProbe,
        taskRepository = taskRepository,
        entityRepository = entityRepository,
        messageRepository = messageRepository,
        cursorDao = db.cursorDao(),
        json = json,
        modelStore = modelStore,
    )

    val nsdDiscovery: NsdDiscovery = NsdDiscovery(context.applicationContext, session)
}
