//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

import 'dart:async';

// ignore: unused_import
import 'dart:convert';
import 'package:segue_remote_api/src/deserialize.dart';
import 'package:dio/dio.dart';

import 'package:segue_remote_api/src/model/pair_request.dart';
import 'package:segue_remote_api/src/model/pair_response.dart';
import 'package:segue_remote_api/src/model/problem.dart';

class PairingApi {
  final Dio _dio;

  const PairingApi(this._dio);

  /// Trades a one-time code (or a proof of it) for a device token.
  /// **QR path:** send &#x60;code&#x60; over the TLS connection pinned to the fingerprint from the QR code. **Typed-code path:** send &#x60;nonce&#x60; and &#x60;proof &#x3D; hex(HMAC-SHA256(key &#x3D; code, msg &#x3D; fingerprint_hex || nonce))&#x60;, where &#x60;fingerprint_hex&#x60; is the lower-case hex SHA-256 of the certificate the phone saw. The QR text is &#x60;segue://pair?h&#x3D;&lt;host&gt;&amp;a&#x3D;&lt;ip:port,...&gt;&amp;fp&#x3D;&lt;sha256 hex&gt;&amp;c&#x3D;&lt;code&gt;&amp;n&#x3D;&lt;name&gt;&#x60; (values percent-encoded).  Codes have six digits, last two minutes, work once, and are replaced after five wrong attempts. At most ten requests per minute per address are served; beyond that the answer is 429 with &#x60;Retry-After&#x60;.
  ///
  /// Parameters:
  /// * [pairRequest]
  /// * [cancelToken] - A [CancelToken] that can be used to cancel the operation
  /// * [headers] - Can be used to add additional headers to the request
  /// * [extras] - Can be used to add flags to the request
  /// * [validateStatus] - A [ValidateStatus] callback that can be used to determine request success based on the HTTP status of the response
  /// * [onSendProgress] - A [ProgressCallback] that can be used to get the send progress
  /// * [onReceiveProgress] - A [ProgressCallback] that can be used to get the receive progress
  ///
  /// Returns a [Future] containing a [Response] with a [PairResponse] as data
  /// Throws [DioException] if API call or serialization fails
  Future<Response<PairResponse>> pair({
    required PairRequest pairRequest,
    CancelToken? cancelToken,
    Map<String, dynamic>? headers,
    Map<String, dynamic>? extra,
    ValidateStatus? validateStatus,
    ProgressCallback? onSendProgress,
    ProgressCallback? onReceiveProgress,
  }) async {
    final _path = r'/remote/v1/pair';
    final _options = Options(
      method: r'POST',
      headers: <String, dynamic>{...?headers},
      extra: <String, dynamic>{'secure': <Map<String, String>>[], ...?extra},
      contentType: 'application/json',
      validateStatus: validateStatus,
    );

    dynamic _bodyData;

    try {
      _bodyData = jsonEncode(pairRequest);
    } catch (error, stackTrace) {
      throw DioException(
        requestOptions: _options.compose(_dio.options, _path),
        type: DioExceptionType.unknown,
        error: error,
        stackTrace: stackTrace,
      );
    }

    final _response = await _dio.request<Object>(
      _path,
      data: _bodyData,
      options: _options,
      cancelToken: cancelToken,
      onSendProgress: onSendProgress,
      onReceiveProgress: onReceiveProgress,
    );

    PairResponse? _responseData;

    try {
      final rawData = _response.data;
      _responseData = rawData == null
          ? null
          : deserialize<PairResponse, PairResponse>(
              rawData,
              'PairResponse',
              growable: true,
            );
    } catch (error, stackTrace) {
      throw DioException(
        requestOptions: _response.requestOptions,
        response: _response,
        type: DioExceptionType.unknown,
        error: error,
        stackTrace: stackTrace,
      );
    }

    return Response<PairResponse>(
      data: _responseData,
      headers: _response.headers,
      isRedirect: _response.isRedirect,
      requestOptions: _response.requestOptions,
      redirects: _response.redirects,
      statusCode: _response.statusCode,
      statusMessage: _response.statusMessage,
      extra: _response.extra,
    );
  }
}
