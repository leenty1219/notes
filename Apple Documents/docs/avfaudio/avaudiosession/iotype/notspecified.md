---
title: "AVAudioSession.IOType.notSpecified"
path: /documentation/avfaudio/avaudiosession/iotype/notspecified
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/iotype/notspecified
kind: case
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.IOType.notSpecified

*Case*

The default audio session I/O type.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
case notSpecified
```

## Discussion

Use this I/O type if your app doesn’t use [`AVCaptureSession`](../../../avfoundation/avcapturesession.md), or doesn’t have any specific requirements for aggregating input and output audio in the same realtime I/O callback. If your app doesn’t use a capture session, it gets aggregated I/O when using the [`playAndRecord`](../category-swift.struct/playandrecord.md) category.

If your app uses a capture session, specifying this value allows the session to start recording without causing glitches in the already running output audio. It also allows the system to use power-saving optimizations.

## See Also

### Choosing an I/O type

- [`AVAudioSession.IOType.aggregated`](aggregated.md) — An I/O type that indicates if audio input and output should be presented in the same realtime I/O callback.
