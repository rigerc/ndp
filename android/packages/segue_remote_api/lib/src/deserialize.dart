import 'package:segue_remote_api/src/model/add_to_queue_request.dart';
import 'package:segue_remote_api/src/model/album_detail.dart';
import 'package:segue_remote_api/src/model/album_info.dart';
import 'package:segue_remote_api/src/model/album_page.dart';
import 'package:segue_remote_api/src/model/artist_detail.dart';
import 'package:segue_remote_api/src/model/artist_info.dart';
import 'package:segue_remote_api/src/model/artist_page.dart';
import 'package:segue_remote_api/src/model/audio_format.dart';
import 'package:segue_remote_api/src/model/capabilities.dart';
import 'package:segue_remote_api/src/model/counts_info.dart';
import 'package:segue_remote_api/src/model/create_smart_playlist.dart';
import 'package:segue_remote_api/src/model/created_playlist.dart';
import 'package:segue_remote_api/src/model/current_output.dart';
import 'package:segue_remote_api/src/model/desktop_info.dart';
import 'package:segue_remote_api/src/model/features.dart';
import 'package:segue_remote_api/src/model/jump_request.dart';
import 'package:segue_remote_api/src/model/library_event.dart';
import 'package:segue_remote_api/src/model/library_event_one_of.dart';
import 'package:segue_remote_api/src/model/library_event_one_of1.dart';
import 'package:segue_remote_api/src/model/library_event_one_of2.dart';
import 'package:segue_remote_api/src/model/library_event_one_of3.dart';
import 'package:segue_remote_api/src/model/library_event_one_of4.dart';
import 'package:segue_remote_api/src/model/library_event_one_of5.dart';
import 'package:segue_remote_api/src/model/library_info.dart';
import 'package:segue_remote_api/src/model/library_message.dart';
import 'package:segue_remote_api/src/model/library_state.dart';
import 'package:segue_remote_api/src/model/load_status.dart';
import 'package:segue_remote_api/src/model/load_status_one_of.dart';
import 'package:segue_remote_api/src/model/load_status_one_of1.dart';
import 'package:segue_remote_api/src/model/love_request.dart';
import 'package:segue_remote_api/src/model/lyric_line.dart';
import 'package:segue_remote_api/src/model/lyrics.dart';
import 'package:segue_remote_api/src/model/mode_request.dart';
import 'package:segue_remote_api/src/model/move_request.dart';
import 'package:segue_remote_api/src/model/now_playing.dart';
import 'package:segue_remote_api/src/model/now_playing_event.dart';
import 'package:segue_remote_api/src/model/output_info.dart';
import 'package:segue_remote_api/src/model/outputs_response.dart';
import 'package:segue_remote_api/src/model/pair_request.dart';
import 'package:segue_remote_api/src/model/pair_response.dart';
import 'package:segue_remote_api/src/model/playback_event.dart';
import 'package:segue_remote_api/src/model/playback_state.dart';
import 'package:segue_remote_api/src/model/playlist_detail.dart';
import 'package:segue_remote_api/src/model/playlist_info.dart';
import 'package:segue_remote_api/src/model/playlist_list.dart';
import 'package:segue_remote_api/src/model/position_anchor.dart';
import 'package:segue_remote_api/src/model/problem.dart';
import 'package:segue_remote_api/src/model/problem_issue.dart';
import 'package:segue_remote_api/src/model/queue_change.dart';
import 'package:segue_remote_api/src/model/queue_event.dart';
import 'package:segue_remote_api/src/model/queue_item.dart';
import 'package:segue_remote_api/src/model/queue_patch.dart';
import 'package:segue_remote_api/src/model/queue_patch_one_of.dart';
import 'package:segue_remote_api/src/model/queue_patch_one_of1.dart';
import 'package:segue_remote_api/src/model/queue_patch_one_of2.dart';
import 'package:segue_remote_api/src/model/queue_patch_one_of3.dart';
import 'package:segue_remote_api/src/model/queue_patch_one_of4.dart';
import 'package:segue_remote_api/src/model/queue_patch_one_of5.dart';
import 'package:segue_remote_api/src/model/queue_source.dart';
import 'package:segue_remote_api/src/model/queue_source_info.dart';
import 'package:segue_remote_api/src/model/queue_source_one_of.dart';
import 'package:segue_remote_api/src/model/queue_source_one_of1.dart';
import 'package:segue_remote_api/src/model/queue_source_one_of2.dart';
import 'package:segue_remote_api/src/model/queue_source_one_of3.dart';
import 'package:segue_remote_api/src/model/queue_source_one_of4.dart';
import 'package:segue_remote_api/src/model/queue_state.dart';
import 'package:segue_remote_api/src/model/rating_request.dart';
import 'package:segue_remote_api/src/model/replace_queue_request.dart';
import 'package:segue_remote_api/src/model/restorable_queue.dart';
import 'package:segue_remote_api/src/model/search_response.dart';
import 'package:segue_remote_api/src/model/seek_request.dart';
import 'package:segue_remote_api/src/model/select_output_request.dart';
import 'package:segue_remote_api/src/model/smart_catalog.dart';
import 'package:segue_remote_api/src/model/smart_field.dart';
import 'package:segue_remote_api/src/model/smart_preview.dart';
import 'package:segue_remote_api/src/model/smart_preview_request.dart';
import 'package:segue_remote_api/src/model/smart_template.dart';
import 'package:segue_remote_api/src/model/snapshot.dart';
import 'package:segue_remote_api/src/model/snapshot_message.dart';
import 'package:segue_remote_api/src/model/song_info.dart';
import 'package:segue_remote_api/src/model/update_smart_playlist.dart';
import 'package:segue_remote_api/src/model/volume_request.dart';
import 'package:segue_remote_api/src/model/ws_message.dart';

final _regList = RegExp(r'^List<(.*)>$');
final _regSet = RegExp(r'^Set<(.*)>$');
final _regMap = RegExp(r'^Map<String,(.*)>$');

ReturnType deserialize<ReturnType, BaseType>(
  dynamic value,
  String targetType, {
  bool growable = true,
}) {
  switch (targetType) {
    case 'String':
      return '$value' as ReturnType;
    case 'int':
      return (value is int ? value : int.parse('$value')) as ReturnType;
    case 'bool':
      if (value is bool) {
        return value as ReturnType;
      }
      final valueString = '$value'.toLowerCase();
      return (valueString == 'true' || valueString == '1') as ReturnType;
    case 'double':
      return (value is double ? value : double.parse('$value')) as ReturnType;
    case 'AddToQueueRequest':
      return AddToQueueRequest.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'AlbumDetail':
      return AlbumDetail.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'AlbumInfo':
      return AlbumInfo.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'AlbumPage':
      return AlbumPage.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'AlbumSortParam':
    case 'ArtistDetail':
      return ArtistDetail.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'ArtistInfo':
      return ArtistInfo.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'ArtistPage':
      return ArtistPage.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'AudioFormat':
      return AudioFormat.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'Capabilities':
      return Capabilities.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'CountsInfo':
      return CountsInfo.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'CreateSmartPlaylist':
      return CreateSmartPlaylist.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'CreatedPlaylist':
      return CreatedPlaylist.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'CurrentOutput':
      return CurrentOutput.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'DesktopInfo':
      return DesktopInfo.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'Features':
      return Features.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'JumpRequest':
      return JumpRequest.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'LibraryEvent':
      return LibraryEvent.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'LibraryEventOneOf':
      return LibraryEventOneOf.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'LibraryEventOneOf1':
      return LibraryEventOneOf1.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'LibraryEventOneOf2':
      return LibraryEventOneOf2.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'LibraryEventOneOf3':
      return LibraryEventOneOf3.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'LibraryEventOneOf4':
      return LibraryEventOneOf4.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'LibraryEventOneOf5':
      return LibraryEventOneOf5.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'LibraryInfo':
      return LibraryInfo.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'LibraryMessage':
      return LibraryMessage.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'LibraryState':
      return LibraryState.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'LoadStatus':
      return LoadStatus.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'LoadStatusOneOf':
      return LoadStatusOneOf.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'LoadStatusOneOf1':
      return LoadStatusOneOf1.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'LoveRequest':
      return LoveRequest.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'LyricLine':
      return LyricLine.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'Lyrics':
      return Lyrics.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'ModeRequest':
      return ModeRequest.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'MoveRequest':
      return MoveRequest.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'NowPlaying':
      return NowPlaying.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'NowPlayingEvent':
      return NowPlayingEvent.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'OrderParam':
    case 'OutputInfo':
      return OutputInfo.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'OutputsResponse':
      return OutputsResponse.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'PairRequest':
      return PairRequest.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'PairResponse':
      return PairResponse.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'PlayStatus':
    case 'PlaybackEvent':
      return PlaybackEvent.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'PlaybackState':
      return PlaybackState.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'PlaylistDetail':
      return PlaylistDetail.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'PlaylistInfo':
      return PlaylistInfo.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'PlaylistList':
      return PlaylistList.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'PositionAnchor':
      return PositionAnchor.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'Problem':
      return Problem.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'ProblemIssue':
      return ProblemIssue.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'QueueChange':
      return QueueChange.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'QueueEvent':
      return QueueEvent.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'QueueItem':
      return QueueItem.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'QueuePatch':
      return QueuePatch.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'QueuePatchOneOf':
      return QueuePatchOneOf.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'QueuePatchOneOf1':
      return QueuePatchOneOf1.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'QueuePatchOneOf2':
      return QueuePatchOneOf2.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'QueuePatchOneOf3':
      return QueuePatchOneOf3.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'QueuePatchOneOf4':
      return QueuePatchOneOf4.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'QueuePatchOneOf5':
      return QueuePatchOneOf5.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'QueuePosition':
    case 'QueueSource':
      return QueueSource.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'QueueSourceInfo':
      return QueueSourceInfo.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'QueueSourceOneOf':
      return QueueSourceOneOf.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'QueueSourceOneOf1':
      return QueueSourceOneOf1.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'QueueSourceOneOf2':
      return QueueSourceOneOf2.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'QueueSourceOneOf3':
      return QueueSourceOneOf3.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'QueueSourceOneOf4':
      return QueueSourceOneOf4.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'QueueState':
      return QueueState.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'RatingRequest':
      return RatingRequest.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'RepeatMode':
    case 'ReplaceQueueRequest':
      return ReplaceQueueRequest.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'RestorableQueue':
      return RestorableQueue.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'SearchGroup':
    case 'SearchResponse':
      return SearchResponse.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'SeekRequest':
      return SeekRequest.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'SelectOutputRequest':
      return SelectOutputRequest.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'SmartCatalog':
      return SmartCatalog.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'SmartField':
      return SmartField.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'SmartPreview':
      return SmartPreview.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'SmartPreviewRequest':
      return SmartPreviewRequest.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'SmartTemplate':
      return SmartTemplate.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'Snapshot':
      return Snapshot.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'SnapshotMessage':
      return SnapshotMessage.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'SongInfo':
      return SongInfo.fromJson(value as Map<String, dynamic>) as ReturnType;
    case 'SourceKind':
    case 'UpdateSmartPlaylist':
      return UpdateSmartPlaylist.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'VolumeRequest':
      return VolumeRequest.fromJson(value as Map<String, dynamic>)
          as ReturnType;
    case 'WsMessage':
      return WsMessage.fromJson(value as Map<String, dynamic>) as ReturnType;
    default:
      RegExpMatch? match;

      if (value is List && (match = _regList.firstMatch(targetType)) != null) {
        targetType = match![1]!; // ignore: parameter_assignments
        return value
                .map<BaseType>(
                  (dynamic v) => deserialize<BaseType, BaseType>(
                    v,
                    targetType,
                    growable: growable,
                  ),
                )
                .toList(growable: growable)
            as ReturnType;
      }
      if (value is Set && (match = _regSet.firstMatch(targetType)) != null) {
        targetType = match![1]!; // ignore: parameter_assignments
        return value
                .map<BaseType>(
                  (dynamic v) => deserialize<BaseType, BaseType>(
                    v,
                    targetType,
                    growable: growable,
                  ),
                )
                .toSet()
            as ReturnType;
      }
      if (value is Map && (match = _regMap.firstMatch(targetType)) != null) {
        targetType = match![1]!.trim(); // ignore: parameter_assignments
        return Map<String, BaseType>.fromIterables(
              value.keys as Iterable<String>,
              value.values.map(
                (dynamic v) => deserialize<BaseType, BaseType>(
                  v,
                  targetType,
                  growable: growable,
                ),
              ),
            )
            as ReturnType;
      }
      break;
  }
  throw Exception('Cannot deserialize');
}
