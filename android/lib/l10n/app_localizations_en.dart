// ignore: unused_import
import 'package:intl/intl.dart' as intl;
import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for English (`en`).
class AppLocalizationsEn extends AppLocalizations {
  AppLocalizationsEn([String locale = 'en']) : super(locale);

  @override
  String get remoteTitle => 'Segue remote';

  @override
  String get appName => 'Segue';

  @override
  String get noDesktopPaired => 'No desktop paired';

  @override
  String get pairPrompt => 'Pair a desktop to control it from here.';

  @override
  String removedTitle(String name) {
    return '$name removed this phone';
  }

  @override
  String get removedBody => 'Pair the desktop again to keep controlling it.';

  @override
  String get connectingTitle => 'Connecting';

  @override
  String get connectingBody => 'Reaching your desktop.';

  @override
  String get offlineTitle => 'Desktop unreachable';

  @override
  String get offlineBody =>
      'Still trying. Check that the desktop is running and that this phone is on the same network or VPN.';

  @override
  String get retry => 'Try again';

  @override
  String get navNowPlaying => 'Now playing';

  @override
  String get navLibrary => 'Library';

  @override
  String get navDevices => 'Devices';

  @override
  String get statusConnectedTo => 'Connected to';

  @override
  String get statusConnectingTo => 'Connecting to';

  @override
  String get statusOffline => 'Offline';

  @override
  String get statusRemovedBy => 'Removed by';

  @override
  String get statusNoDesktop => 'No desktop';

  @override
  String onDesktop(String name) {
    return 'On $name';
  }

  @override
  String get nothingPlaying => 'Nothing is playing on the desktop.';

  @override
  String get loveTrack => 'Love track';

  @override
  String get unloveTrack => 'Remove love';

  @override
  String get shuffle => 'Shuffle';

  @override
  String get previousTrack => 'Previous track';

  @override
  String get nextTrack => 'Next track';

  @override
  String get play => 'Play';

  @override
  String get pause => 'Pause';

  @override
  String get repeatOff => 'Repeat: off';

  @override
  String get repeatAll => 'Repeat: all';

  @override
  String get repeatOne => 'Repeat: one';

  @override
  String get playbackPosition => 'Playback position';

  @override
  String get desktopVolume => 'Desktop volume';

  @override
  String get queue => 'Queue';

  @override
  String get lyrics => 'Lyrics';

  @override
  String get upNext => 'Up next';

  @override
  String get queueEmpty => 'The queue is empty.';

  @override
  String get reorderTrack => 'Drag to reorder';

  @override
  String get noLyrics => 'No lyrics for this song.';

  @override
  String get commandFailed => 'The desktop did not accept that.';

  @override
  String get loadFailed => 'Could not load this from the desktop.';

  @override
  String get libraryNotLoaded => 'Library not loaded';

  @override
  String get libraryNotLoadedBody =>
      'The desktop has not finished loading its library. This page fills in when it does.';

  @override
  String get libraryLoadFailedBody =>
      'The desktop could not load its library. Check it there, then try again.';

  @override
  String loadingProgress(int done, int total) {
    return 'Loading… $done of $total';
  }

  @override
  String loadingCount(int done) {
    return 'Loading… $done';
  }

  @override
  String libraryLoaded(String time) {
    return 'Loaded $time';
  }

  @override
  String get searchHint => 'Search desktop library';

  @override
  String get clearSearch => 'Clear search';

  @override
  String get tabPlaylists => 'Playlists';

  @override
  String get tabAlbums => 'Albums';

  @override
  String get tabArtists => 'Artists';

  @override
  String get songs => 'Songs';

  @override
  String get recentlyAdded => 'Recently added';

  @override
  String get noPlaylists => 'No playlists on the desktop.';

  @override
  String get noAlbums => 'No albums yet.';

  @override
  String get noArtists => 'No artists yet.';

  @override
  String get noPlaylistsMatch => 'No playlists match.';

  @override
  String get noAlbumsMatch => 'No albums match.';

  @override
  String get noArtistsMatch => 'No artists match.';

  @override
  String songCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count songs',
      one: '1 song',
    );
    return '$_temp0';
  }

  @override
  String albumCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count albums',
      one: '1 album',
    );
    return '$_temp0';
  }

  @override
  String get smartPlaylist => 'Smart playlist';

  @override
  String get playNext => 'Play next';

  @override
  String get addToQueue => 'Add to queue';

  @override
  String get startedOnDesktop => 'Playing on the desktop';

  @override
  String get willPlayNext => 'Will play next';

  @override
  String get addedToQueue => 'Added to the queue';

  @override
  String get rules => 'Rules';

  @override
  String get noRules => 'This playlist has no readable rules.';

  @override
  String get matchAll => 'Match all of';

  @override
  String get matchAny => 'Match any of';

  @override
  String get ruleSort => 'Sort';

  @override
  String get ruleOrder => 'Order';

  @override
  String get ruleLimit => 'Limit';

  @override
  String get ruleOffset => 'Offset';

  @override
  String get opIs => 'is';

  @override
  String get opIsNot => 'is not';

  @override
  String get opGt => 'is greater than';

  @override
  String get opLt => 'is less than';

  @override
  String get opContains => 'contains';

  @override
  String get opNotContains => 'does not contain';

  @override
  String get opStartsWith => 'starts with';

  @override
  String get opEndsWith => 'ends with';

  @override
  String get opInTheRange => 'is in the range';

  @override
  String get opBefore => 'is before';

  @override
  String get opAfter => 'is after';

  @override
  String get opInTheLast => 'is in the last (days)';

  @override
  String get opNotInTheLast => 'is not in the last (days)';

  @override
  String get opInPlaylist => 'is in playlist';

  @override
  String get opNotInPlaylist => 'is not in playlist';

  @override
  String get addDesktop => 'Add a desktop';

  @override
  String get addDesktopIntro =>
      'On your Segue desktop, open Phone remote and scan the pairing code.';

  @override
  String get scanQr => 'Scan QR code';

  @override
  String get scanHint => 'Point the camera at the code on your desktop.';

  @override
  String get cameraUnavailable =>
      'The camera is not available. Allow camera access, or enter the pairing code instead.';

  @override
  String get invalidQr => 'That is not a Segue pairing code.';

  @override
  String get enterPairingCode => 'Enter pairing code';

  @override
  String get chooseDesktopIntro => 'Choose the desktop you want to pair with.';

  @override
  String get onThisNetwork => 'On this network';

  @override
  String get searchingNetwork => 'Searching the network...';

  @override
  String get noDesktopsOnNetwork =>
      'No desktops found. Use Enter address manually if you are on a VPN.';

  @override
  String get discoveryFailed =>
      'This phone could not search the network. Enter the address manually instead.';

  @override
  String get readyToPair => 'Ready to pair';

  @override
  String get pair => 'Pair';

  @override
  String get pairedConnected => 'Paired, connected';

  @override
  String get pairedDesktop => 'Paired';

  @override
  String get pairedDesktops => 'Paired desktops';

  @override
  String get switchTo => 'Switch';

  @override
  String get forget => 'Forget';

  @override
  String get cancel => 'Cancel';

  @override
  String forgetTitle(String name) {
    return 'Forget $name?';
  }

  @override
  String get forgetBody =>
      'This phone will stop controlling that desktop. You can pair again later.';

  @override
  String get enterAddressManually => 'Enter address manually';

  @override
  String get enterAddressHelp =>
      'Use the address the desktop shows on its Phone remote screen, for example over a VPN.';

  @override
  String get addressLabel => 'Address (host:port)';

  @override
  String get addressInvalid => 'Enter an address like 192.168.1.20:47290.';

  @override
  String get continueLabel => 'Continue';

  @override
  String get pairDesktopTitle => 'Pair desktop';

  @override
  String get contactingDesktop => 'Contacting the desktop...';

  @override
  String get confirmFingerprintTitle => 'Check the fingerprint';

  @override
  String confirmFingerprintBody(String name) {
    return '$name shows a short fingerprint on its Phone remote screen. Make sure it matches before you continue.';
  }

  @override
  String get fingerprintMatches => 'It matches';

  @override
  String get fingerprintMismatch =>
      'This is not the desktop that advertised itself. Do not continue.';

  @override
  String pairingCodeFor(String name) {
    return 'Pairing code for $name';
  }

  @override
  String get pairingCodeLabel => 'Pairing code';

  @override
  String get codeTooShort => 'Enter the six digit code.';

  @override
  String get pairDesktop => 'Pair desktop';

  @override
  String get pairWrongCode =>
      'That code is wrong or has expired. Check the desktop for a new one.';

  @override
  String get pairRateLimited =>
      'Too many attempts. Wait a minute and try again.';

  @override
  String get pairUnreachable =>
      'Could not reach the desktop, or its certificate did not match.';

  @override
  String get pairFailed => 'The desktop refused to pair.';

  @override
  String get mediaChannelName => 'Desktop remote';
}
