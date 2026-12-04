import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../core/format.dart';
import '../../data/pairing/pairing_payload.dart';
import '../../data/pairing/pairing_service.dart';
import '../../l10n/app_localizations.dart';
import '../../state/pairing_providers.dart';
import '../../state/session.dart';
import '../theme.dart';
import '../widgets/library_widgets.dart';
import '../widgets/discovered_list.dart';

/// Where to pair: addresses to try, a display name, and the fingerprint the
/// desktop advertised (a hint only).
class PairTarget {
  const PairTarget({
    required this.addresses,
    this.name,
    this.advertisedFingerprint,
  });
  final List<HostPort> addresses;
  final String? name;
  final String? advertisedFingerprint;
}

String pairingErrorText(AppLocalizations l, PairingException e) =>
    switch (e.failure) {
      PairingFailure.wrongCode => l.pairWrongCode,
      PairingFailure.rateLimited => l.pairRateLimited,
      PairingFailure.unreachable => l.pairUnreachable,
      PairingFailure.failed => l.pairFailed,
    };

/// "Enter pairing code": pick a desktop on the network or type its address.
class ChooseDesktopPage extends ConsumerStatefulWidget {
  const ChooseDesktopPage({super.key});

  @override
  ConsumerState<ChooseDesktopPage> createState() => _ChooseDesktopPageState();
}

class _ChooseDesktopPageState extends ConsumerState<ChooseDesktopPage> {
  final _address = TextEditingController();
  String? _error;

  @override
  void dispose() {
    _address.dispose();
    super.dispose();
  }

  void _continue() {
    final l = AppLocalizations.of(context);
    final parsed = HostPort.tryParse(_address.text);
    if (parsed == null) {
      setState(() => _error = l.addressInvalid);
      return;
    }
    context.push('/devices/pair', extra: PairTarget(addresses: [parsed]));
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return Scaffold(
      appBar: AppBar(title: Text(l.enterPairingCode)),
      body: ListView(
        padding: const EdgeInsets.fromLTRB(16, 8, 16, 24),
        children: [
          Text(
            l.chooseDesktopIntro,
            style: const TextStyle(color: SegueColors.darkMuted),
          ),
          SectionTitle(l.onThisNetwork),
          const DiscoveredList(),
          SectionTitle(l.enterAddressManually),
          Text(
            l.enterAddressHelp,
            style: const TextStyle(color: SegueColors.darkMuted, fontSize: 12),
          ),
          const SizedBox(height: 8),
          TextField(
            key: const ValueKey('manual-address'),
            controller: _address,
            keyboardType: TextInputType.url,
            autocorrect: false,
            onSubmitted: (_) => _continue(),
            decoration: InputDecoration(
              hintText: '192.168.1.20:47290',
              labelText: l.addressLabel,
              errorText: _error,
            ),
          ),
          const SizedBox(height: 10),
          FilledButton(
            key: const ValueKey('manual-continue'),
            onPressed: _continue,
            child: Text(l.continueLabel),
          ),
        ],
      ),
    );
  }
}

enum _Step { probing, probeFailed, confirm, code, pairing }

/// Check the fingerprint, then type the code. The proof is only sent after
/// the person confirms that the short fingerprint matches the desktop's
/// screen: without that, a device that spoofs mDNS could record the proof
/// and brute-force the six digit code offline.
class PairPage extends ConsumerStatefulWidget {
  const PairPage({super.key, required this.target});
  final PairTarget target;

  @override
  ConsumerState<PairPage> createState() => _PairPageState();
}

class _PairPageState extends ConsumerState<PairPage> {
  _Step _step = _Step.probing;
  HostPort? _address;
  String? _fingerprint;
  String? _error;
  final _code = TextEditingController();

  @override
  void initState() {
    super.initState();
    _probe();
  }

  @override
  void dispose() {
    _code.dispose();
    super.dispose();
  }

  Future<void> _probe() async {
    setState(() {
      _step = _Step.probing;
      _error = null;
    });
    final service = ref.read(pairingServiceProvider);
    PairingException? last;
    for (final address in widget.target.addresses) {
      try {
        final fp = await service.probe(address);
        if (!mounted) return;
        setState(() {
          _address = address;
          _fingerprint = fp;
          _step = _Step.confirm;
        });
        return;
      } on PairingException catch (e) {
        last = e;
      }
    }
    if (!mounted) return;
    setState(() {
      _step = _Step.probeFailed;
      _error = last == null
          ? null
          : pairingErrorText(AppLocalizations.of(context), last);
    });
  }

  Future<void> _submit() async {
    final l = AppLocalizations.of(context);
    final code = _code.text.replaceAll(RegExp(r'\s'), '');
    if (code.length < 6) {
      setState(() => _error = l.codeTooShort);
      return;
    }
    setState(() {
      _step = _Step.pairing;
      _error = null;
    });
    try {
      final record = await ref
          .read(pairingServiceProvider)
          .pairWithTypedCode(
            address: _address!,
            fingerprintSeen: _fingerprint!,
            code: code,
          );
      if (widget.target.name != null && record.name.isEmpty) {
        // Keep the advertised name if the desktop sent none.
      }
      await ref.read(sessionProvider.notifier).addDesktop(record);
      if (mounted) context.go('/playing');
    } on PairingException catch (e) {
      if (!mounted) return;
      setState(() {
        _step = _Step.code;
        _error = pairingErrorText(AppLocalizations.of(context), e);
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final advertised = widget.target.advertisedFingerprint;
    final mismatch =
        advertised != null &&
        _fingerprint != null &&
        advertised.toLowerCase() != _fingerprint!.toLowerCase();
    final name = widget.target.name ?? _address?.toString() ?? '';
    return Scaffold(
      appBar: AppBar(title: Text(l.pairDesktopTitle)),
      body: ListView(
        padding: const EdgeInsets.fromLTRB(16, 8, 16, 24),
        children: [
          switch (_step) {
            _Step.probing => Padding(
              padding: const EdgeInsets.all(32),
              child: Column(
                children: [
                  const CircularProgressIndicator(),
                  const SizedBox(height: 12),
                  Text(l.contactingDesktop),
                ],
              ),
            ),
            _Step.probeFailed => Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  _error ?? l.pairUnreachable,
                  key: const ValueKey('probe-error'),
                  style: const TextStyle(color: SegueColors.error),
                ),
                const SizedBox(height: 12),
                OutlinedButton(onPressed: _probe, child: Text(l.retry)),
              ],
            ),
            _Step.confirm => _confirm(l, name, mismatch),
            _Step.code || _Step.pairing => _codeEntry(l, name),
          },
        ],
      ),
    );
  }

  Widget _confirm(AppLocalizations l, String name, bool mismatch) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          l.confirmFingerprintTitle,
          style: const TextStyle(fontSize: 22, fontWeight: FontWeight.w600),
        ),
        const SizedBox(height: 8),
        Text(
          l.confirmFingerprintBody(name),
          style: const TextStyle(color: SegueColors.darkMuted),
        ),
        const SizedBox(height: 18),
        Center(
          child: Container(
            padding: const EdgeInsets.symmetric(horizontal: 22, vertical: 16),
            decoration: BoxDecoration(
              color: SegueColors.surface,
              borderRadius: BorderRadius.circular(12),
              border: Border.all(color: SegueColors.line),
            ),
            child: Text(
              shortFingerprint(_fingerprint!),
              key: const ValueKey('short-fingerprint'),
              style: const TextStyle(
                fontSize: 32,
                fontWeight: FontWeight.w600,
                letterSpacing: 2,
                fontFeatures: [FontFeature.tabularFigures()],
              ),
            ),
          ),
        ),
        const SizedBox(height: 18),
        if (mismatch)
          Text(
            l.fingerprintMismatch,
            key: const ValueKey('fingerprint-mismatch'),
            style: const TextStyle(color: SegueColors.error),
          )
        else
          FilledButton(
            key: const ValueKey('fingerprint-matches'),
            onPressed: () => setState(() => _step = _Step.code),
            child: Text(l.fingerprintMatches),
          ),
        const SizedBox(height: 8),
        OutlinedButton(onPressed: () => context.pop(), child: Text(l.cancel)),
      ],
    );
  }

  Widget _codeEntry(AppLocalizations l, String name) {
    final busy = _step == _Step.pairing;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          l.pairingCodeFor(name),
          style: const TextStyle(fontSize: 18, fontWeight: FontWeight.w600),
        ),
        const SizedBox(height: 12),
        TextField(
          key: const ValueKey('pairing-code'),
          controller: _code,
          enabled: !busy,
          autofocus: true,
          keyboardType: TextInputType.number,
          maxLength: 7,
          autocorrect: false,
          onSubmitted: (_) => _submit(),
          decoration: InputDecoration(
            labelText: l.pairingCodeLabel,
            errorText: _error,
            counterText: '',
          ),
        ),
        const SizedBox(height: 10),
        FilledButton(
          key: const ValueKey('pair-submit'),
          onPressed: busy ? null : _submit,
          child: busy
              ? const SizedBox(
                  width: 20,
                  height: 20,
                  child: CircularProgressIndicator(strokeWidth: 2),
                )
              : Text(l.pairDesktop),
        ),
      ],
    );
  }
}

/// QR scanning: the code carries the fingerprint, so there is nothing to
/// confirm.
class ScanPage extends ConsumerStatefulWidget {
  const ScanPage({super.key});

  @override
  ConsumerState<ScanPage> createState() => _ScanPageState();
}

class _ScanPageState extends ConsumerState<ScanPage> {
  bool _busy = false;
  String? _message;
  String? _lastText;

  Future<void> _onCode(String text) async {
    if (_busy || text == _lastText) return;
    _lastText = text;
    final l = AppLocalizations.of(context);
    final PairingPayload payload;
    try {
      payload = PairingPayload.parse(text);
    } on FormatException {
      setState(() => _message = l.invalidQr);
      return;
    }
    setState(() {
      _busy = true;
      _message = null;
    });
    try {
      final record = await ref.read(pairingServiceProvider).pairWithQr(payload);
      await ref.read(sessionProvider.notifier).addDesktop(record);
      if (mounted) context.go('/playing');
    } on PairingException catch (e) {
      if (!mounted) return;
      setState(() {
        _busy = false;
        _lastText = null;
        _message = pairingErrorText(AppLocalizations.of(context), e);
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final builder = ref.watch(qrScannerBuilderProvider);
    return Scaffold(
      appBar: AppBar(title: Text(l.scanQr)),
      body: Column(
        children: [
          Expanded(child: builder(context, _onCode)),
          Padding(
            padding: const EdgeInsets.all(16),
            child: _busy
                ? const CircularProgressIndicator()
                : Text(
                    _message ?? l.scanHint,
                    key: const ValueKey('scan-message'),
                    textAlign: TextAlign.center,
                    style: TextStyle(
                      color: _message == null
                          ? SegueColors.darkMuted
                          : SegueColors.error,
                    ),
                  ),
          ),
        ],
      ),
    );
  }
}
