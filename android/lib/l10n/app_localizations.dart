import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:intl/intl.dart' as intl;

import 'app_localizations_en.dart';

// ignore_for_file: type=lint

/// Callers can lookup localized strings with an instance of AppLocalizations
/// returned by `AppLocalizations.of(context)`.
///
/// Applications need to include `AppLocalizations.delegate()` in their app's
/// `localizationDelegates` list, and the locales they support in the app's
/// `supportedLocales` list. For example:
///
/// ```dart
/// import 'l10n/app_localizations.dart';
///
/// return MaterialApp(
///   localizationsDelegates: AppLocalizations.localizationsDelegates,
///   supportedLocales: AppLocalizations.supportedLocales,
///   home: MyApplicationHome(),
/// );
/// ```
///
/// ## Update pubspec.yaml
///
/// Please make sure to update your pubspec.yaml to include the following
/// packages:
///
/// ```yaml
/// dependencies:
///   # Internationalization support.
///   flutter_localizations:
///     sdk: flutter
///   intl: any # Use the pinned version from flutter_localizations
///
///   # Rest of dependencies
/// ```
///
/// ## iOS Applications
///
/// iOS applications define key application metadata, including supported
/// locales, in an Info.plist file that is built into the application bundle.
/// To configure the locales supported by your app, you’ll need to edit this
/// file.
///
/// First, open your project’s ios/Runner.xcworkspace Xcode workspace file.
/// Then, in the Project Navigator, open the Info.plist file under the Runner
/// project’s Runner folder.
///
/// Next, select the Information Property List item, select Add Item from the
/// Editor menu, then select Localizations from the pop-up menu.
///
/// Select and expand the newly-created Localizations item then, for each
/// locale your application supports, add a new item and select the locale
/// you wish to add from the pop-up menu in the Value field. This list should
/// be consistent with the languages listed in the AppLocalizations.supportedLocales
/// property.
abstract class AppLocalizations {
  AppLocalizations(String locale)
    : localeName = intl.Intl.canonicalizedLocale(locale.toString());

  final String localeName;

  static AppLocalizations of(BuildContext context) {
    return Localizations.of<AppLocalizations>(context, AppLocalizations)!;
  }

  static const LocalizationsDelegate<AppLocalizations> delegate =
      _AppLocalizationsDelegate();

  /// A list of this localizations delegate along with the default localizations
  /// delegates.
  ///
  /// Returns a list of localizations delegates containing this delegate along with
  /// GlobalMaterialLocalizations.delegate, GlobalCupertinoLocalizations.delegate,
  /// and GlobalWidgetsLocalizations.delegate.
  ///
  /// Additional delegates can be added by appending to this list in
  /// MaterialApp. This list does not have to be used at all if a custom list
  /// of delegates is preferred or required.
  static const List<LocalizationsDelegate<dynamic>> localizationsDelegates =
      <LocalizationsDelegate<dynamic>>[
        delegate,
        GlobalMaterialLocalizations.delegate,
        GlobalCupertinoLocalizations.delegate,
        GlobalWidgetsLocalizations.delegate,
      ];

  /// A list of this localizations delegate's supported locales.
  static const List<Locale> supportedLocales = <Locale>[Locale('en')];

  /// No description provided for @remoteTitle.
  ///
  /// In en, this message translates to:
  /// **'Segue remote'**
  String get remoteTitle;

  /// No description provided for @appName.
  ///
  /// In en, this message translates to:
  /// **'Segue'**
  String get appName;

  /// No description provided for @noDesktopPaired.
  ///
  /// In en, this message translates to:
  /// **'No desktop paired'**
  String get noDesktopPaired;

  /// No description provided for @pairPrompt.
  ///
  /// In en, this message translates to:
  /// **'Pair a desktop to control it from here.'**
  String get pairPrompt;

  /// No description provided for @removedTitle.
  ///
  /// In en, this message translates to:
  /// **'{name} removed this phone'**
  String removedTitle(String name);

  /// No description provided for @removedBody.
  ///
  /// In en, this message translates to:
  /// **'Pair the desktop again to keep controlling it.'**
  String get removedBody;

  /// No description provided for @connectingTitle.
  ///
  /// In en, this message translates to:
  /// **'Connecting'**
  String get connectingTitle;

  /// No description provided for @connectingBody.
  ///
  /// In en, this message translates to:
  /// **'Reaching your desktop.'**
  String get connectingBody;

  /// No description provided for @offlineTitle.
  ///
  /// In en, this message translates to:
  /// **'Desktop unreachable'**
  String get offlineTitle;

  /// No description provided for @offlineBody.
  ///
  /// In en, this message translates to:
  /// **'Still trying. Check that the desktop is running and that this phone is on the same network or VPN.'**
  String get offlineBody;

  /// No description provided for @retry.
  ///
  /// In en, this message translates to:
  /// **'Try again'**
  String get retry;

  /// No description provided for @navNowPlaying.
  ///
  /// In en, this message translates to:
  /// **'Now playing'**
  String get navNowPlaying;

  /// No description provided for @navLibrary.
  ///
  /// In en, this message translates to:
  /// **'Library'**
  String get navLibrary;

  /// No description provided for @navDevices.
  ///
  /// In en, this message translates to:
  /// **'Devices'**
  String get navDevices;

  /// No description provided for @statusConnectedTo.
  ///
  /// In en, this message translates to:
  /// **'Connected to'**
  String get statusConnectedTo;

  /// No description provided for @statusConnectingTo.
  ///
  /// In en, this message translates to:
  /// **'Connecting to'**
  String get statusConnectingTo;

  /// No description provided for @statusOffline.
  ///
  /// In en, this message translates to:
  /// **'Offline'**
  String get statusOffline;

  /// No description provided for @statusRemovedBy.
  ///
  /// In en, this message translates to:
  /// **'Removed by'**
  String get statusRemovedBy;

  /// No description provided for @statusNoDesktop.
  ///
  /// In en, this message translates to:
  /// **'No desktop'**
  String get statusNoDesktop;

  /// No description provided for @onDesktop.
  ///
  /// In en, this message translates to:
  /// **'On {name}'**
  String onDesktop(String name);

  /// No description provided for @nothingPlaying.
  ///
  /// In en, this message translates to:
  /// **'Nothing is playing on the desktop.'**
  String get nothingPlaying;

  /// No description provided for @loveTrack.
  ///
  /// In en, this message translates to:
  /// **'Love track'**
  String get loveTrack;

  /// No description provided for @unloveTrack.
  ///
  /// In en, this message translates to:
  /// **'Remove love'**
  String get unloveTrack;

  /// No description provided for @shuffle.
  ///
  /// In en, this message translates to:
  /// **'Shuffle'**
  String get shuffle;

  /// No description provided for @previousTrack.
  ///
  /// In en, this message translates to:
  /// **'Previous track'**
  String get previousTrack;

  /// No description provided for @nextTrack.
  ///
  /// In en, this message translates to:
  /// **'Next track'**
  String get nextTrack;

  /// No description provided for @play.
  ///
  /// In en, this message translates to:
  /// **'Play'**
  String get play;

  /// No description provided for @pause.
  ///
  /// In en, this message translates to:
  /// **'Pause'**
  String get pause;

  /// No description provided for @repeatOff.
  ///
  /// In en, this message translates to:
  /// **'Repeat: off'**
  String get repeatOff;

  /// No description provided for @repeatAll.
  ///
  /// In en, this message translates to:
  /// **'Repeat: all'**
  String get repeatAll;

  /// No description provided for @repeatOne.
  ///
  /// In en, this message translates to:
  /// **'Repeat: one'**
  String get repeatOne;

  /// No description provided for @playbackPosition.
  ///
  /// In en, this message translates to:
  /// **'Playback position'**
  String get playbackPosition;

  /// No description provided for @desktopVolume.
  ///
  /// In en, this message translates to:
  /// **'Desktop volume'**
  String get desktopVolume;

  /// No description provided for @queue.
  ///
  /// In en, this message translates to:
  /// **'Queue'**
  String get queue;

  /// No description provided for @lyrics.
  ///
  /// In en, this message translates to:
  /// **'Lyrics'**
  String get lyrics;

  /// No description provided for @upNext.
  ///
  /// In en, this message translates to:
  /// **'Up next'**
  String get upNext;

  /// No description provided for @queueEmpty.
  ///
  /// In en, this message translates to:
  /// **'The queue is empty.'**
  String get queueEmpty;

  /// No description provided for @reorderTrack.
  ///
  /// In en, this message translates to:
  /// **'Drag to reorder'**
  String get reorderTrack;

  /// No description provided for @noLyrics.
  ///
  /// In en, this message translates to:
  /// **'No lyrics for this song.'**
  String get noLyrics;

  /// No description provided for @commandFailed.
  ///
  /// In en, this message translates to:
  /// **'The desktop did not accept that.'**
  String get commandFailed;

  /// No description provided for @loadFailed.
  ///
  /// In en, this message translates to:
  /// **'Could not load this from the desktop.'**
  String get loadFailed;

  /// No description provided for @libraryNotLoaded.
  ///
  /// In en, this message translates to:
  /// **'Library not loaded'**
  String get libraryNotLoaded;

  /// No description provided for @libraryNotLoadedBody.
  ///
  /// In en, this message translates to:
  /// **'The desktop has not finished loading its library. This page fills in when it does.'**
  String get libraryNotLoadedBody;

  /// No description provided for @libraryLoadFailedBody.
  ///
  /// In en, this message translates to:
  /// **'The desktop could not load its library. Check it there, then try again.'**
  String get libraryLoadFailedBody;

  /// No description provided for @loadingProgress.
  ///
  /// In en, this message translates to:
  /// **'Loading… {done} of {total}'**
  String loadingProgress(int done, int total);

  /// No description provided for @loadingCount.
  ///
  /// In en, this message translates to:
  /// **'Loading… {done}'**
  String loadingCount(int done);

  /// No description provided for @libraryLoaded.
  ///
  /// In en, this message translates to:
  /// **'Loaded {time}'**
  String libraryLoaded(String time);

  /// No description provided for @searchHint.
  ///
  /// In en, this message translates to:
  /// **'Search desktop library'**
  String get searchHint;

  /// No description provided for @clearSearch.
  ///
  /// In en, this message translates to:
  /// **'Clear search'**
  String get clearSearch;

  /// No description provided for @tabPlaylists.
  ///
  /// In en, this message translates to:
  /// **'Playlists'**
  String get tabPlaylists;

  /// No description provided for @tabAlbums.
  ///
  /// In en, this message translates to:
  /// **'Albums'**
  String get tabAlbums;

  /// No description provided for @tabArtists.
  ///
  /// In en, this message translates to:
  /// **'Artists'**
  String get tabArtists;

  /// No description provided for @songs.
  ///
  /// In en, this message translates to:
  /// **'Songs'**
  String get songs;

  /// No description provided for @recentlyAdded.
  ///
  /// In en, this message translates to:
  /// **'Recently added'**
  String get recentlyAdded;

  /// No description provided for @noPlaylists.
  ///
  /// In en, this message translates to:
  /// **'No playlists on the desktop.'**
  String get noPlaylists;

  /// No description provided for @noAlbums.
  ///
  /// In en, this message translates to:
  /// **'No albums yet.'**
  String get noAlbums;

  /// No description provided for @noArtists.
  ///
  /// In en, this message translates to:
  /// **'No artists yet.'**
  String get noArtists;

  /// No description provided for @noPlaylistsMatch.
  ///
  /// In en, this message translates to:
  /// **'No playlists match.'**
  String get noPlaylistsMatch;

  /// No description provided for @noAlbumsMatch.
  ///
  /// In en, this message translates to:
  /// **'No albums match.'**
  String get noAlbumsMatch;

  /// No description provided for @noArtistsMatch.
  ///
  /// In en, this message translates to:
  /// **'No artists match.'**
  String get noArtistsMatch;

  /// No description provided for @songCount.
  ///
  /// In en, this message translates to:
  /// **'{count, plural, =1{1 song} other{{count} songs}}'**
  String songCount(int count);

  /// No description provided for @albumCount.
  ///
  /// In en, this message translates to:
  /// **'{count, plural, =1{1 album} other{{count} albums}}'**
  String albumCount(int count);

  /// No description provided for @smartPlaylist.
  ///
  /// In en, this message translates to:
  /// **'Smart playlist'**
  String get smartPlaylist;

  /// No description provided for @playNext.
  ///
  /// In en, this message translates to:
  /// **'Play next'**
  String get playNext;

  /// No description provided for @addToQueue.
  ///
  /// In en, this message translates to:
  /// **'Add to queue'**
  String get addToQueue;

  /// No description provided for @startedOnDesktop.
  ///
  /// In en, this message translates to:
  /// **'Playing on the desktop'**
  String get startedOnDesktop;

  /// No description provided for @willPlayNext.
  ///
  /// In en, this message translates to:
  /// **'Will play next'**
  String get willPlayNext;

  /// No description provided for @addedToQueue.
  ///
  /// In en, this message translates to:
  /// **'Added to the queue'**
  String get addedToQueue;

  /// No description provided for @rules.
  ///
  /// In en, this message translates to:
  /// **'Rules'**
  String get rules;

  /// No description provided for @noRules.
  ///
  /// In en, this message translates to:
  /// **'This playlist has no readable rules.'**
  String get noRules;

  /// No description provided for @matchAll.
  ///
  /// In en, this message translates to:
  /// **'Match all of'**
  String get matchAll;

  /// No description provided for @matchAny.
  ///
  /// In en, this message translates to:
  /// **'Match any of'**
  String get matchAny;

  /// No description provided for @ruleSort.
  ///
  /// In en, this message translates to:
  /// **'Sort'**
  String get ruleSort;

  /// No description provided for @ruleOrder.
  ///
  /// In en, this message translates to:
  /// **'Order'**
  String get ruleOrder;

  /// No description provided for @ruleLimit.
  ///
  /// In en, this message translates to:
  /// **'Limit'**
  String get ruleLimit;

  /// No description provided for @ruleOffset.
  ///
  /// In en, this message translates to:
  /// **'Offset'**
  String get ruleOffset;

  /// No description provided for @opIs.
  ///
  /// In en, this message translates to:
  /// **'is'**
  String get opIs;

  /// No description provided for @opIsNot.
  ///
  /// In en, this message translates to:
  /// **'is not'**
  String get opIsNot;

  /// No description provided for @opGt.
  ///
  /// In en, this message translates to:
  /// **'is greater than'**
  String get opGt;

  /// No description provided for @opLt.
  ///
  /// In en, this message translates to:
  /// **'is less than'**
  String get opLt;

  /// No description provided for @opContains.
  ///
  /// In en, this message translates to:
  /// **'contains'**
  String get opContains;

  /// No description provided for @opNotContains.
  ///
  /// In en, this message translates to:
  /// **'does not contain'**
  String get opNotContains;

  /// No description provided for @opStartsWith.
  ///
  /// In en, this message translates to:
  /// **'starts with'**
  String get opStartsWith;

  /// No description provided for @opEndsWith.
  ///
  /// In en, this message translates to:
  /// **'ends with'**
  String get opEndsWith;

  /// No description provided for @opInTheRange.
  ///
  /// In en, this message translates to:
  /// **'is in the range'**
  String get opInTheRange;

  /// No description provided for @opBefore.
  ///
  /// In en, this message translates to:
  /// **'is before'**
  String get opBefore;

  /// No description provided for @opAfter.
  ///
  /// In en, this message translates to:
  /// **'is after'**
  String get opAfter;

  /// No description provided for @opInTheLast.
  ///
  /// In en, this message translates to:
  /// **'is in the last (days)'**
  String get opInTheLast;

  /// No description provided for @opNotInTheLast.
  ///
  /// In en, this message translates to:
  /// **'is not in the last (days)'**
  String get opNotInTheLast;

  /// No description provided for @opInPlaylist.
  ///
  /// In en, this message translates to:
  /// **'is in playlist'**
  String get opInPlaylist;

  /// No description provided for @opNotInPlaylist.
  ///
  /// In en, this message translates to:
  /// **'is not in playlist'**
  String get opNotInPlaylist;

  /// No description provided for @addDesktop.
  ///
  /// In en, this message translates to:
  /// **'Add a desktop'**
  String get addDesktop;

  /// No description provided for @addDesktopIntro.
  ///
  /// In en, this message translates to:
  /// **'On your Segue desktop, open Phone remote and scan the pairing code.'**
  String get addDesktopIntro;

  /// No description provided for @scanQr.
  ///
  /// In en, this message translates to:
  /// **'Scan QR code'**
  String get scanQr;

  /// No description provided for @scanHint.
  ///
  /// In en, this message translates to:
  /// **'Point the camera at the code on your desktop.'**
  String get scanHint;

  /// No description provided for @cameraUnavailable.
  ///
  /// In en, this message translates to:
  /// **'The camera is not available. Allow camera access, or enter the pairing code instead.'**
  String get cameraUnavailable;

  /// No description provided for @invalidQr.
  ///
  /// In en, this message translates to:
  /// **'That is not a Segue pairing code.'**
  String get invalidQr;

  /// No description provided for @enterPairingCode.
  ///
  /// In en, this message translates to:
  /// **'Enter pairing code'**
  String get enterPairingCode;

  /// No description provided for @chooseDesktopIntro.
  ///
  /// In en, this message translates to:
  /// **'Choose the desktop you want to pair with.'**
  String get chooseDesktopIntro;

  /// No description provided for @onThisNetwork.
  ///
  /// In en, this message translates to:
  /// **'On this network'**
  String get onThisNetwork;

  /// No description provided for @searchingNetwork.
  ///
  /// In en, this message translates to:
  /// **'Searching the network...'**
  String get searchingNetwork;

  /// No description provided for @noDesktopsOnNetwork.
  ///
  /// In en, this message translates to:
  /// **'No desktops found. Use Enter address manually if you are on a VPN.'**
  String get noDesktopsOnNetwork;

  /// No description provided for @discoveryFailed.
  ///
  /// In en, this message translates to:
  /// **'This phone could not search the network. Enter the address manually instead.'**
  String get discoveryFailed;

  /// No description provided for @readyToPair.
  ///
  /// In en, this message translates to:
  /// **'Ready to pair'**
  String get readyToPair;

  /// No description provided for @pair.
  ///
  /// In en, this message translates to:
  /// **'Pair'**
  String get pair;

  /// No description provided for @pairedConnected.
  ///
  /// In en, this message translates to:
  /// **'Paired, connected'**
  String get pairedConnected;

  /// No description provided for @pairedDesktop.
  ///
  /// In en, this message translates to:
  /// **'Paired'**
  String get pairedDesktop;

  /// No description provided for @pairedDesktops.
  ///
  /// In en, this message translates to:
  /// **'Paired desktops'**
  String get pairedDesktops;

  /// No description provided for @switchTo.
  ///
  /// In en, this message translates to:
  /// **'Switch'**
  String get switchTo;

  /// No description provided for @forget.
  ///
  /// In en, this message translates to:
  /// **'Forget'**
  String get forget;

  /// No description provided for @cancel.
  ///
  /// In en, this message translates to:
  /// **'Cancel'**
  String get cancel;

  /// No description provided for @forgetTitle.
  ///
  /// In en, this message translates to:
  /// **'Forget {name}?'**
  String forgetTitle(String name);

  /// No description provided for @forgetBody.
  ///
  /// In en, this message translates to:
  /// **'This phone will stop controlling that desktop. You can pair again later.'**
  String get forgetBody;

  /// No description provided for @enterAddressManually.
  ///
  /// In en, this message translates to:
  /// **'Enter address manually'**
  String get enterAddressManually;

  /// No description provided for @enterAddressHelp.
  ///
  /// In en, this message translates to:
  /// **'Use the address the desktop shows on its Phone remote screen, for example over a VPN.'**
  String get enterAddressHelp;

  /// No description provided for @addressLabel.
  ///
  /// In en, this message translates to:
  /// **'Address (host:port)'**
  String get addressLabel;

  /// No description provided for @addressInvalid.
  ///
  /// In en, this message translates to:
  /// **'Enter an address like 192.168.1.20:47290.'**
  String get addressInvalid;

  /// No description provided for @continueLabel.
  ///
  /// In en, this message translates to:
  /// **'Continue'**
  String get continueLabel;

  /// No description provided for @pairDesktopTitle.
  ///
  /// In en, this message translates to:
  /// **'Pair desktop'**
  String get pairDesktopTitle;

  /// No description provided for @contactingDesktop.
  ///
  /// In en, this message translates to:
  /// **'Contacting the desktop...'**
  String get contactingDesktop;

  /// No description provided for @confirmFingerprintTitle.
  ///
  /// In en, this message translates to:
  /// **'Check the fingerprint'**
  String get confirmFingerprintTitle;

  /// No description provided for @confirmFingerprintBody.
  ///
  /// In en, this message translates to:
  /// **'{name} shows a short fingerprint on its Phone remote screen. Make sure it matches before you continue.'**
  String confirmFingerprintBody(String name);

  /// No description provided for @fingerprintMatches.
  ///
  /// In en, this message translates to:
  /// **'It matches'**
  String get fingerprintMatches;

  /// No description provided for @fingerprintMismatch.
  ///
  /// In en, this message translates to:
  /// **'This is not the desktop that advertised itself. Do not continue.'**
  String get fingerprintMismatch;

  /// No description provided for @pairingCodeFor.
  ///
  /// In en, this message translates to:
  /// **'Pairing code for {name}'**
  String pairingCodeFor(String name);

  /// No description provided for @pairingCodeLabel.
  ///
  /// In en, this message translates to:
  /// **'Pairing code'**
  String get pairingCodeLabel;

  /// No description provided for @codeTooShort.
  ///
  /// In en, this message translates to:
  /// **'Enter the six digit code.'**
  String get codeTooShort;

  /// No description provided for @pairDesktop.
  ///
  /// In en, this message translates to:
  /// **'Pair desktop'**
  String get pairDesktop;

  /// No description provided for @pairWrongCode.
  ///
  /// In en, this message translates to:
  /// **'That code is wrong or has expired. Check the desktop for a new one.'**
  String get pairWrongCode;

  /// No description provided for @pairRateLimited.
  ///
  /// In en, this message translates to:
  /// **'Too many attempts. Wait a minute and try again.'**
  String get pairRateLimited;

  /// No description provided for @pairUnreachable.
  ///
  /// In en, this message translates to:
  /// **'Could not reach the desktop, or its certificate did not match.'**
  String get pairUnreachable;

  /// No description provided for @pairFailed.
  ///
  /// In en, this message translates to:
  /// **'The desktop refused to pair.'**
  String get pairFailed;

  /// No description provided for @mediaChannelName.
  ///
  /// In en, this message translates to:
  /// **'Desktop remote'**
  String get mediaChannelName;
}

class _AppLocalizationsDelegate
    extends LocalizationsDelegate<AppLocalizations> {
  const _AppLocalizationsDelegate();

  @override
  Future<AppLocalizations> load(Locale locale) {
    return SynchronousFuture<AppLocalizations>(lookupAppLocalizations(locale));
  }

  @override
  bool isSupported(Locale locale) =>
      <String>['en'].contains(locale.languageCode);

  @override
  bool shouldReload(_AppLocalizationsDelegate old) => false;
}

AppLocalizations lookupAppLocalizations(Locale locale) {
  // Lookup logic when only language code is specified.
  switch (locale.languageCode) {
    case 'en':
      return AppLocalizationsEn();
  }

  throw FlutterError(
    'AppLocalizations.delegate failed to load unsupported locale "$locale". This is likely '
    'an issue with the localizations generation tool. Please file an issue '
    'on GitHub with a reproducible sample app and the gen-l10n configuration '
    'that was used.',
  );
}
