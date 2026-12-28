package life.openlife.ui.tasks

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch
import life.openlife.data.repo.HostProbe
import life.openlife.data.repo.LocalTask
import life.openlife.data.repo.SyncEngine
import life.openlife.data.repo.TaskRepository
import life.openlife.data.session.SessionStore
import life.openlife.di.AppContainer

data class TasksUiState(
    val draft: String = "",
    val tasks: List<LocalTask> = emptyList(),
    val hostReachable: Boolean = false,
    val signedIn: Boolean = false,
    val syncing: Boolean = false,
    val message: String? = null,
)

class TasksViewModel(
    private val tasks: TaskRepository,
    private val sync: SyncEngine,
    hostProbe: HostProbe,
    session: SessionStore,
) : ViewModel() {
    private val draft = MutableStateFlow("")

    val ui: StateFlow<TasksUiState> = combine(
        combine(draft, tasks.observeTasks(), hostProbe.reachableUrl) { d, list, url ->
            Triple(d, list, url)
        },
        session.session,
        sync.isSyncing,
        sync.error,
    ) { triple, sess, busy, err ->
        TasksUiState(
            draft = triple.first,
            tasks = triple.second,
            hostReachable = triple.third != null,
            signedIn = sess.signedIn,
            syncing = busy,
            message = err,
        )
    }.stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), TasksUiState())

    fun setDraft(value: String) {
        draft.value = value
    }

    fun addDraft() {
        val title = draft.value.trim()
        if (title.isEmpty()) return
        viewModelScope.launch {
            tasks.createTask(title)
            draft.value = ""
            sync.runSync()
        }
    }

    fun toggleComplete(task: LocalTask) {
        viewModelScope.launch {
            tasks.setCompleted(task.clientId, task.completedAt == null)
            sync.runSync()
        }
    }

    fun syncNow() {
        viewModelScope.launch { sync.runSync() }
    }

    companion object {
        fun factory(container: AppContainer): ViewModelProvider.Factory =
            object : ViewModelProvider.Factory {
                @Suppress("UNCHECKED_CAST")
                override fun <T : ViewModel> create(modelClass: Class<T>): T {
                    return TasksViewModel(
                        tasks = container.taskRepository,
                        sync = container.syncEngine,
                        hostProbe = container.hostProbe,
                        session = container.session,
                    ) as T
                }
            }
    }
}
