package nl.bsgb.ndp

import android.Manifest
import android.content.pm.PackageManager
import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioTrack
import android.os.Build
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import com.ryanheise.audioservice.AudioServiceActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel

/**
 * The remote plays no audio, but Android only routes media buttons (Bluetooth,
 * headset) to the app that last played local audio. `claimMediaButtons` plays
 * about a second of silence to take that role; see
 * docs/decisions/android-media-session.md.
 */
class MainActivity : AudioServiceActivity() {
    private var pendingPermission: MethodChannel.Result? = null

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "segue/media")
            .setMethodCallHandler { call, result ->
                when (call.method) {
                    "claimMediaButtons" -> {
                        playSilence()
                        result.success(null)
                    }
                    "requestNotificationPermission" -> requestNotifications(result)
                    else -> result.notImplemented()
                }
            }
    }

    private fun requestNotifications(result: MethodChannel.Result) {
        if (Build.VERSION.SDK_INT < 33 ||
            ContextCompat.checkSelfPermission(this, Manifest.permission.POST_NOTIFICATIONS) ==
            PackageManager.PERMISSION_GRANTED
        ) {
            result.success(true)
            return
        }
        pendingPermission?.success(false)
        pendingPermission = result
        ActivityCompat.requestPermissions(
            this,
            arrayOf(Manifest.permission.POST_NOTIFICATIONS),
            REQUEST_NOTIFICATIONS,
        )
    }

    override fun onRequestPermissionsResult(
        requestCode: Int,
        permissions: Array<out String>,
        grantResults: IntArray,
    ) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (requestCode == REQUEST_NOTIFICATIONS) {
            pendingPermission?.success(
                grantResults.isNotEmpty() && grantResults[0] == PackageManager.PERMISSION_GRANTED,
            )
            pendingPermission = null
        }
    }

    /** One second of 8 kHz mono silence. No audio focus is requested. */
    private fun playSilence() {
        val track = AudioTrack.Builder()
            .setAudioAttributes(
                AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_MEDIA)
                    .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                    .build(),
            )
            .setAudioFormat(
                AudioFormat.Builder()
                    .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                    .setSampleRate(8000)
                    .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                    .build(),
            )
            .setBufferSizeInBytes(16000)
            .setTransferMode(AudioTrack.MODE_STREAM)
            .build()
        track.play()
        Thread {
            // 8000 samples of 16 bit = 16000 bytes = one second.
            val silence = ByteArray(1600)
            repeat(10) { track.write(silence, 0, silence.size) }
            track.stop()
            track.release()
        }.start()
    }

    private companion object {
        const val REQUEST_NOTIFICATIONS = 4711
    }
}
