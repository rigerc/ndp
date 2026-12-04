import 'dart:async';
import 'dart:io';
import 'dart:typed_data';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:path_provider/path_provider.dart';

import 'session.dart';

/// Cover art bytes by id and size: a small memory cache over a disk cache in
/// the app's temporary directory. Requests carry the device token (the
/// pinned Dio adds it).
class CoverCache {
  CoverCache(this._load, {this.maxMemory = 80});

  final Future<Uint8List> Function(String id, int size) _load;
  final int maxMemory;
  final _memory = <String, Uint8List>{};
  final _inflight = <String, Future<Uint8List?>>{};
  final _failures = <String, int>{};

  /// How many times fetching [id] failed (the desktop may not have the
  /// image yet, so the widget layer retries a few times).
  int failures(String desktop, String id, int size) =>
      _failures[_key(desktop, id, size)] ?? 0;
  Directory? _dir;
  bool _dirTried = false;

  Future<Directory?> _directory() async {
    if (_dirTried) return _dir;
    _dirTried = true;
    try {
      final base = await getTemporaryDirectory();
      _dir = await Directory('${base.path}/covers').create(recursive: true);
    } on Object {
      _dir = null; // No plugin (tests): memory only.
    }
    return _dir;
  }

  String _key(String desktop, String id, int size) =>
      '${desktop}_${id}_$size'.replaceAll(RegExp(r'[^A-Za-z0-9_.-]'), '_');

  /// The cached file for the media notification, if it was fetched.
  Future<Uri?> fileUri(String desktop, String id, int size) async {
    final dir = await _directory();
    if (dir == null) return null;
    final file = File('${dir.path}/${_key(desktop, id, size)}');
    return file.existsSync() ? file.uri : null;
  }

  Future<Uint8List?> get(String desktop, String id, int size) {
    final key = _key(desktop, id, size);
    final hit = _memory.remove(key);
    if (hit != null) {
      _memory[key] = hit; // most recently used last
      return Future.value(hit);
    }
    return _inflight[key] ??= _fetch(
      key,
      id,
      size,
    ).whenComplete(() => _inflight.remove(key));
  }

  Future<Uint8List?> _fetch(String key, String id, int size) async {
    final dir = await _directory();
    final file = dir == null ? null : File('${dir.path}/$key');
    try {
      if (file != null && file.existsSync()) {
        final bytes = await file.readAsBytes();
        _remember(key, bytes);
        return bytes;
      }
      final bytes = await _load(id, size);
      if (bytes.isEmpty) {
        _failures[key] = (_failures[key] ?? 0) + 1;
        return null;
      }
      _failures.remove(key);
      _remember(key, bytes);
      if (file != null) {
        try {
          await file.writeAsBytes(bytes, flush: true);
        } on Object {
          // The disk cache is optional.
        }
      }
      return bytes;
    } on Object {
      _failures[key] = (_failures[key] ?? 0) + 1;
      return null;
    }
  }

  void _remember(String key, Uint8List bytes) {
    _memory[key] = bytes;
    while (_memory.length > maxMemory) {
      _memory.remove(_memory.keys.first);
    }
  }
}

final coverCacheProvider = Provider<CoverCache>((ref) {
  return CoverCache((id, size) async {
    final api = ref.read(apiProvider);
    if (api == null) throw StateError('offline');
    return api.artwork(id, size: size);
  });
});

class CoverKey {
  const CoverKey(this.id, this.size);
  final String id;
  final int size;

  @override
  bool operator ==(Object other) =>
      other is CoverKey && other.id == id && other.size == size;

  @override
  int get hashCode => Object.hash(id, size);
}

/// The bytes of one cover, or null when there is none (the widget then draws
/// its placeholder). Waits for the connection: it is retried when the API
/// appears.
final coverProvider = FutureProvider.family<Uint8List?, CoverKey>((
  ref,
  key,
) async {
  final desktop = ref.watch(sessionProvider.select((s) => s.desktop?.id));
  final hasApi = ref.watch(apiProvider.select((a) => a != null));
  if (desktop == null || !hasApi) return null;
  final cache = ref.read(coverCacheProvider);
  final bytes = await cache.get(desktop, key.id, key.size);
  if (bytes == null && cache.failures(desktop, key.id, key.size) < 3) {
    // The desktop may still be fetching this cover: ask again shortly.
    final timer = Timer(const Duration(seconds: 6), ref.invalidateSelf);
    ref.onDispose(timer.cancel);
  }
  return bytes;
});
