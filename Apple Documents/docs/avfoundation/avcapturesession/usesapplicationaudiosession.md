---
title: "usesApplicationAudioSession"
path: /documentation/avfoundation/avcapturesession/usesapplicationaudiosession
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/usesapplicationaudiosession
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# usesApplicationAudioSession

*Instance Property*

A Boolean value that indicates whether the capture session uses the app’s shared audio session.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var usesApplicationAudioSession: Bool { get set }
```

## Discussion

The default value is [`true`](../../swift/true.md). If you set the value to [`false`](../../swift/false.md), the capture session uses a private [`AVAudioSession`](../../avfaudio/avaudiosession.md) instance for audio recording, which may cause interruptions if your app uses its own audio session for playback.

## See Also

### Configuring the app’s audio session

- [`automaticallyConfiguresApplicationAudioSession`](automaticallyconfiguresapplicationaudiosession.md) — A Boolean value that indicates whether the capture session automatically changes settings in the app’s shared audio session.
- [`configuresApplicationAudioSessionToMixWithOthers`](configuresapplicationaudiosessiontomixwithothers.md) — A Boolean value that Indicates whether the capture session configures the app’s audio session to mix with others.
- [`configuresApplicationAudioSessionForBluetoothHighQualityRecording`](configuresapplicationaudiosessionforbluetoothhighqualityrecording.md) — A Boolean value that indicates whether the capture session configures the app’s audio session for bluetooth high-quality recording.
