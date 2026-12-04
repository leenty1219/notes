---
title: "stereo"
path: /documentation/avfaudio/avaudiosession/polarpattern/stereo
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/polarpattern/stereo
kind: property
module: AVFAudio
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# stereo

*Type Property*

A polar pattern that captures a stereo image of an audio source.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
static let stereo: AVAudioSession.PolarPattern
```

## Discussion

If you select a data source with this polar pattern, call [`setPreferredInputOrientation(_:)`](../setpreferredinputorientation(__)~bd2920.md) on your audio session to ensure that left and right are correctly oriented in the captured audio.

## See Also

### Getting standard polar patterns

- [`cardioid`](cardioid.md) — A data source that’s most sensitive to sound from the direction of the data source and is nearly insensitive to sound from the opposite direction.
- [`subcardioid`](subcardioid.md) — A data source that’s most sensitive to sound from the direction of the data source and is less sensitive to sound from the opposite direction.
- [`omnidirectional`](omnidirectional.md) — A data source that’s equally sensitive to sound from any direction.
