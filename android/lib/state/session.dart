import 'dart:async';

import 'package:connectivity_plus/connectivity_plus.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:web_socket_channel/io.dart';

import '../data/net/pinned_http.dart';
import '../data/pairing/pairing_payload.dart';
import '../data/remote/events.dart';
import '../data/remote/position.dart';
import '../data/remote/remote_api.dart';
import '../data/store/desktop_record.dart';
import '../data/store/desktop_store.dart';

/// Where the link to the active desktop stands.
enum LinkStatus {
  /// No desktop is paired or selected.
  none,

  /// Trying to reach the desktop (first time, or again after a drop).
  connecting,

  /// The events socket is open.
  connected,

  /// The desktop cannot be reached; retrying with back-off.
  offline,

  /// The desktop removed this phone (token revoked). The pairing is gone.
  revoked,
}

/// Immutable view of the connection for the UI.
class Session {
  const Session({
    this.status = LinkStatus.none,
    this.desktops = const [],
    this.desktop,
    this.data,
    this.api,
    this.address,
    this.attempt = 0,
    this.loaded = false,
  });

  final LinkStatus status;

  /// Every paired desktop.
  final List<DesktopRecord> desktops;

  /// The active desktop; kept after [LinkStatus.revoked] so the UI can name it.
  final DesktopRecord? desktop;

  /// The desktop's player state; null until the first snapshot.
  final DesktopState? data;
  final RemoteApi? api;

  /// The address the socket is open on.
  final HostPort? address;
  final int attempt;

  /// Whether the stored pairings were read yet.
  final bool loaded;

  bool get connected => status == LinkStatus.connected;

  Session copyWith({
    LinkStatus? status,
    List<DesktopRecord>? desktops,
    Object? desktop = _keep,
    Object? data = _keep,
    Object? api = _keep,
    Object? address = _keep,
    int? attempt,
    bool? loaded,
  }) => Session(
    status: status ?? this.status,
    desktops: desktops ?? this.desktops,
    desktop: identical(desktop, _keep)
        ? this.desktop
        : desktop as DesktopRecord?,
    data: identical(data, _keep) ? this.data : data as DesktopState?,
    api: identical(api, _keep) ? this.api : api as RemoteApi?,
    address: identical(address, _keep) ? this.address : address as HostPort?,
    attempt: attempt ?? this.attempt,
    loaded: loaded ?? this.loaded,
  );

  static const _keep = Object();
}

/// The token was refused: the desktop no longer knows this phone.
class RevokedException implements Exception {
  const RevokedException();
}

/// An open events socket: JSON text frames until it closes.
abstract class EventSocket {
  Stream<String> get messages;

  /// The WebSocket close code once [messages] is done.
  int? get closeCode;
  Future<void> close();
}

typedef EventSocketFactory =
    Future<EventSocket> Function(
      DesktopRecord desktop,
      HostPort address,
      int? since,
    );

typedef RemoteApiFactory =
    RemoteApi Function(DesktopRecord desktop, HostPort address);

/// Close code the desktop sends when the token was revoked.
const closeCodeRevoked = 4401;

/// Seconds to wait before reconnect attempt [attempt] (1 based): 1, 2, 4, 8,
/// then 15 at most.
Duration reconnectDelay(int attempt) {
  if (attempt < 1) return Duration.zero;
  final seconds = 1 << (attempt - 1).clamp(0, 4);
  return Duration(seconds: seconds > 15 ? 15 : seconds);
}

/// The real socket: TLS pinned to the desktop's fingerprint, token in the
/// `Authorization` header, pings so a dead network is noticed.
Future<EventSocket> connectIoEventSocket(
  DesktopRecord desktop,
  HostPort address,
  int? since,
) async {
  final uri = Uri(
    scheme: 'wss',
    host: address.host,
    port: address.port,
    path: '/remote/v1/events',
    queryParameters: since == null ? null : {'since': '$since'},
  );
  final channel = IOWebSocketChannel.connect(
    uri,
    headers: {'Authorization': 'Bearer ${desktop.token}'},
    customClient: pinnedHttpClient(desktop.fingerprint),
    pingInterval: const Duration(seconds: 15),
    connectTimeout: const Duration(seconds: 6),
  );
  try {
    await channel.ready;
  } on Object catch (e) {
    if (e.toString().contains('401')) throw const RevokedException();
    rethrow;
  }
  return _IoEventSocket(channel);
}

class _IoEventSocket implements EventSocket {
  _IoEventSocket(this._channel);
  final IOWebSocketChannel _channel;

  @override
  Stream<String> get messages =>
      _channel.stream.where((m) => m is String).cast<String>();

  @override
  int? get closeCode => _channel.closeCode;

  @override
  Future<void> close() => _channel.sink.close();
}

/// Tells the session when the phone's network changed.
abstract class NetworkWatcher {
  Stream<void> get changes;
}

class ConnectivityNetworkWatcher implements NetworkWatcher {
  @override
  Stream<void> get changes => Connectivity().onConnectivityChanged
      .map((_) {})
      .distinct((a, b) => false);
}

final desktopStoreProvider = Provider<DesktopStore>(
  (ref) => SecureDesktopStore(),
);
final eventSocketFactoryProvider = Provider<EventSocketFactory>(
  (ref) => connectIoEventSocket,
);
final remoteApiFactoryProvider = Provider<RemoteApiFactory>(
  (ref) =>
      (desktop, address) => DioRemoteApi(
        pinnedDio(
          address: address,
          fingerprintHex: desktop.fingerprint,
          token: desktop.token,
        ),
      ),
);
final networkWatcherProvider = Provider<NetworkWatcher>(
  (ref) => ConnectivityNetworkWatcher(),
);
final reconnectDelayProvider = Provider<Duration Function(int)>(
  (ref) => reconnectDelay,
);
final nowMsProvider = Provider<int Function()>(
  (ref) =>
      () => DateTime.now().millisecondsSinceEpoch,
);
final clockSyncProvider = Provider<ClockSync>((ref) => ClockSync());

final sessionProvider = NotifierProvider<SessionController, Session>(
  SessionController.new,
);

/// The API of the connected desktop, or null.
final apiProvider = Provider<RemoteApi?>(
  (ref) => ref.watch(sessionProvider.select((s) => s.api)),
);

/// Owns the connection: loads the pairings, keeps one events socket open to
/// the active desktop, applies what arrives to [DesktopState] and reconnects
/// with `?since=<last seq>` after drops and network changes.
class SessionController extends Notifier<Session> {
  int _generation = 0;
  EventSocket? _socket;
  Completer<void>? _wake;
  StreamSubscription<void>? _network;
  bool _disposed = false;

  @override
  Session build() {
    ref.onDispose(() {
      _disposed = true;
      _generation++;
      _network?.cancel();
      _socket?.close();
      _wake?.complete();
    });
    _network = ref.read(networkWatcherProvider).changes.listen(_onNetwork);
    return const Session();
  }

  DesktopStore get _store => ref.read(desktopStoreProvider);

  /// Reads the stored pairings and connects to the active one.
  Future<void> start() async {
    final desktops = await _store.load();
    final activeId = await _store.activeId();
    if (_disposed) return;
    state = state.copyWith(desktops: desktops, loaded: true);
    final active =
        desktops.where((d) => d.id == activeId).firstOrNull ??
        desktops.firstOrNull;
    if (active != null) _connectTo(active);
  }

  /// Saves a freshly paired desktop and connects to it.
  Future<void> addDesktop(DesktopRecord record) async {
    final desktops = [
      ...state.desktops.where((d) => d.id != record.id),
      record,
    ];
    await _store.save(desktops);
    await _store.setActiveId(record.id);
    state = state.copyWith(desktops: desktops);
    _connectTo(record);
  }

  Future<void> switchTo(String id) async {
    final target = state.desktops.where((d) => d.id == id).firstOrNull;
    if (target == null) return;
    await _store.setActiveId(id);
    _connectTo(target);
  }

  /// Forgets a desktop (the desktop keeps its record of this phone until the
  /// user revokes it there).
  Future<void> forget(String id) async {
    final desktops = state.desktops.where((d) => d.id != id).toList();
    await _store.save(desktops);
    final wasActive = state.desktop?.id == id;
    state = state.copyWith(desktops: desktops);
    if (!wasActive) return;
    final next = desktops.firstOrNull;
    if (next != null) {
      await _store.setActiveId(next.id);
      _connectTo(next);
    } else {
      await _store.setActiveId(null);
      _stop();
      state = state.copyWith(
        status: LinkStatus.none,
        desktop: null,
        data: null,
        api: null,
        address: null,
        attempt: 0,
      );
    }
  }

  /// Shows a love change at once; the desktop's own event confirms it.
  void markLoved(String songId, bool loved) {
    final data = state.data;
    final track = data?.track;
    if (data == null || track == null || track.id != songId) return;
    state = state.copyWith(
      data: data.copyWith(
        nowPlaying: NowPlaying(
          song: track.copyWith(loved: loved),
          coverId: data.nowPlaying.coverId,
        ),
      ),
    );
  }

  /// Skips the back-off wait and tries again now.
  void retryNow() => _nudge();

  void _stop() {
    _generation++;
    final socket = _socket;
    _socket = null;
    socket?.close();
    _nudge();
  }

  void _connectTo(DesktopRecord desktop) {
    _stop();
    final generation = _generation;
    state = state.copyWith(
      status: LinkStatus.connecting,
      desktop: desktop,
      data: null,
      api: null,
      address: null,
      attempt: 0,
    );
    unawaited(_loop(generation));
  }

  void _nudge() {
    final wake = _wake;
    _wake = null;
    if (wake != null && !wake.isCompleted) wake.complete();
  }

  void _onNetwork(void _) {
    if (state.status == LinkStatus.connected) {
      // The old socket may be dead without knowing it: drop it and come
      // back with `since`.
      _socket?.close();
    } else {
      _nudge();
    }
  }

  Future<void> _loop(int generation) async {
    var attempt = 0;
    while (generation == _generation && !_disposed) {
      final desktop = state.desktop;
      if (desktop == null) return;
      final outcome = await _connectOnce(generation, desktop);
      if (generation != _generation || _disposed) return;
      switch (outcome) {
        case _Outcome.revoked:
          await _onRevoked(generation, desktop);
          return;
        case _Outcome.dropped:
          attempt = 1;
        case _Outcome.failed:
          attempt++;
      }
      state = state.copyWith(
        status: LinkStatus.offline,
        api: null,
        address: null,
        attempt: attempt,
      );
      final wake = _wake = Completer<void>();
      await Future.any([
        Future<void>.delayed(ref.read(reconnectDelayProvider)(attempt)),
        wake.future,
      ]);
      if (generation != _generation || _disposed) return;
      state = state.copyWith(status: LinkStatus.connecting);
    }
  }

  Future<void> _onRevoked(int generation, DesktopRecord desktop) async {
    final desktops = state.desktops.where((d) => d.id != desktop.id).toList();
    await _store.save(desktops);
    if (await _store.activeId() == desktop.id) await _store.setActiveId(null);
    if (generation != _generation || _disposed) return;
    state = state.copyWith(
      status: LinkStatus.revoked,
      desktops: desktops,
      api: null,
      address: null,
      data: null,
    );
  }

  Future<_Outcome> _connectOnce(int generation, DesktopRecord desktop) async {
    final factory = ref.read(eventSocketFactoryProvider);
    final since = state.data?.seq;
    for (final address in desktop.addresses) {
      if (generation != _generation) return _Outcome.failed;
      final EventSocket socket;
      try {
        socket = await factory(desktop, address, since);
      } on RevokedException {
        return _Outcome.revoked;
      } on Object {
        continue;
      }
      if (generation != _generation) {
        unawaited(socket.close());
        return _Outcome.failed;
      }
      _socket = socket;
      final api = ref.read(remoteApiFactoryProvider)(desktop, address);
      final preferred = desktop.addresses.first == address
          ? desktop
          : desktop.withPreferred(address);
      if (!identical(preferred, desktop)) unawaited(_remember(preferred));
      state = state.copyWith(
        status: LinkStatus.connected,
        api: api,
        address: address,
        attempt: 0,
        desktop: preferred,
      );
      unawaited(_syncClock(generation, api));
      await _pump(generation, socket);
      if (identical(_socket, socket)) _socket = null;
      return socket.closeCode == closeCodeRevoked
          ? _Outcome.revoked
          : _Outcome.dropped;
    }
    return _Outcome.failed;
  }

  Future<void> _remember(DesktopRecord record) async {
    final desktops = [
      for (final d in state.desktops) d.id == record.id ? record : d,
    ];
    state = state.copyWith(desktops: desktops);
    await _store.save(desktops);
  }

  Future<void> _syncClock(int generation, RemoteApi api) async {
    try {
      final date = await api.serverDate();
      if (generation == _generation) {
        ref
            .read(clockSyncProvider)
            .observeDate(date, ref.read(nowMsProvider)());
      }
    } on Object {
      // The seek bar still works; anchors refine the offset.
    }
  }

  Future<void> _pump(int generation, EventSocket socket) async {
    final done = Completer<void>();
    final clock = ref.read(clockSyncProvider);
    final now = ref.read(nowMsProvider);
    final subscription = socket.messages.listen(
      (text) {
        if (generation != _generation) return;
        final message = WsMessage.parse(text);
        if (message == null) return;
        final base = state.data ?? const DesktopState();
        if (state.data == null && message is! SnapshotMessage) return;
        final next = base.apply(message);
        if (message is SnapshotMessage || message is PlaybackMessage) {
          clock.observeAnchor(next.playback.position, now());
        }
        state = state.copyWith(data: next);
        if (next.queue.stale) unawaited(_reloadQueue(generation));
      },
      onError: (Object _) {
        if (!done.isCompleted) done.complete();
      },
      onDone: () {
        if (!done.isCompleted) done.complete();
      },
      cancelOnError: true,
    );
    await done.future;
    unawaited(subscription.cancel());
  }

  Future<void> _reloadQueue(int generation) async {
    final api = state.api;
    if (api == null) return;
    try {
      final json = await api.queue();
      if (generation != _generation) return;
      final data = state.data;
      if (data != null) {
        state = state.copyWith(data: data.withQueue(QueueModel.parse(json)));
      }
    } on Object {
      // Stays stale; the next queue event or reconnect retries.
    }
  }
}

enum _Outcome { revoked, dropped, failed }
