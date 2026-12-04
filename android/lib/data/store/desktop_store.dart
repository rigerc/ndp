import 'dart:convert';

import 'package:flutter_secure_storage/flutter_secure_storage.dart';

import 'desktop_record.dart';

/// Where paired desktops (with their tokens) are kept.
abstract class DesktopStore {
  Future<List<DesktopRecord>> load();
  Future<void> save(List<DesktopRecord> desktops);
  Future<String?> activeId();
  Future<void> setActiveId(String? id);
}

/// The Android Keystore backed store.
class SecureDesktopStore implements DesktopStore {
  SecureDesktopStore([FlutterSecureStorage? storage])
    : _storage = storage ?? const FlutterSecureStorage();

  final FlutterSecureStorage _storage;
  static const _desktopsKey = 'segue.desktops';
  static const _activeKey = 'segue.active';

  @override
  Future<List<DesktopRecord>> load() async {
    try {
      final raw = await _storage.read(key: _desktopsKey);
      if (raw == null) return const [];
      final json = jsonDecode(raw);
      if (json is! List) return const [];
      return [for (final item in json) ?DesktopRecord.tryFromJson(item)];
    } on Object {
      return const [];
    }
  }

  @override
  Future<void> save(List<DesktopRecord> desktops) => _storage.write(
    key: _desktopsKey,
    value: jsonEncode([for (final d in desktops) d.toJson()]),
  );

  @override
  Future<String?> activeId() => _storage.read(key: _activeKey);

  @override
  Future<void> setActiveId(String? id) => id == null
      ? _storage.delete(key: _activeKey)
      : _storage.write(key: _activeKey, value: id);
}

/// For tests.
class MemoryDesktopStore implements DesktopStore {
  MemoryDesktopStore([List<DesktopRecord> initial = const [], this._active])
    : _desktops = List.of(initial);

  List<DesktopRecord> _desktops;
  String? _active;

  @override
  Future<List<DesktopRecord>> load() async => List.of(_desktops);

  @override
  Future<void> save(List<DesktopRecord> desktops) async =>
      _desktops = List.of(desktops);

  @override
  Future<String?> activeId() async => _active;

  @override
  Future<void> setActiveId(String? id) async => _active = id;
}
