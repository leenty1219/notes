---
title: "preferredInputOrientation"
path: /documentation/avfaudio/avaudiosession/preferredinputorientation
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/preferredinputorientation
kind: property
module: AVFAudio
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# preferredInputOrientation

*Instance Property*

The audio session’s preferred stereo input orientation.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
var preferredInputOrientation: AVAudioSession.StereoOrientation { get }
```

## See Also

### Enabling stereo recording

- [`inputOrientation`](inputorientation.md) — An orientation value that dictates which directions represent left and right when capturing audio from a built-in microphone configured for stereo recording.
- [`setPreferredInputOrientation(_:)`](setpreferredinputorientation(__)~bd2920.md) — Sets the audio session’s preferred stereo input orientation.
- [`AVAudioSession.StereoOrientation`](stereoorientation.md) — Constants that define the supported stereo orientations.
