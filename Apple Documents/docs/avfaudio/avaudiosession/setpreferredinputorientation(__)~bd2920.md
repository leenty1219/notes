---
title: "setPreferredInputOrientation(_:)"
path: /documentation/avfaudio/avaudiosession/setpreferredinputorientation(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/setpreferredinputorientation(_:)
kind: method
module: AVFAudio
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# setPreferredInputOrientation(_:)

*Instance Method*

Sets the audio session’s preferred stereo input orientation.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
func setPreferredInputOrientation(_ orientation: AVAudioSession.StereoOrientation) throws
```

## Parameters

- `orientation`: The stereo orientation.

## Discussion

Configure the input orientation to match how the user is holding the device when they begin recording. In a single-window app, set the input orientation to a value corresponding to the app’s user interface orientation.

## See Also

### Enabling stereo recording

- [`inputOrientation`](inputorientation.md) — An orientation value that dictates which directions represent left and right when capturing audio from a built-in microphone configured for stereo recording.
- [`preferredInputOrientation`](preferredinputorientation.md) — The audio session’s preferred stereo input orientation.
- [`AVAudioSession.StereoOrientation`](stereoorientation.md) — Constants that define the supported stereo orientations.
