---
title: "omnidirectional"
path: /documentation/avfaudio/avaudiosession/polarpattern/omnidirectional
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/polarpattern/omnidirectional
kind: property
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# omnidirectional

*Type Property*

A data source that’s equally sensitive to sound from any direction.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let omnidirectional: AVAudioSession.PolarPattern
```

## Discussion

The omnidirectional pattern is circular and picks up sounds from all directions at the same level.

![The omnidirectional pattern picks up sounds equally from all directions.](https://developer.apple.com/images/com.apple.avfaudio/media-3039131@2x.png)

## See Also

### Getting standard polar patterns

- [`stereo`](stereo.md) — A polar pattern that captures a stereo image of an audio source.
- [`cardioid`](cardioid.md) — A data source that’s most sensitive to sound from the direction of the data source and is nearly insensitive to sound from the opposite direction.
- [`subcardioid`](subcardioid.md) — A data source that’s most sensitive to sound from the direction of the data source and is less sensitive to sound from the opposite direction.
