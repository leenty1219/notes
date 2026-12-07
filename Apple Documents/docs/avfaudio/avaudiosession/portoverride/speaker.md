---
title: "AVAudioSession.PortOverride.speaker"
path: /documentation/avfaudio/avaudiosession/portoverride/speaker
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/portoverride/speaker
kind: case
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, visionOS"
---

# AVAudioSession.PortOverride.speaker

*Case*

A value that indicates to override the current inputs and outputs, and route audio to the built-in speaker and microphone.

**Availability:** iOS, iPadOS, Mac Catalyst, visionOS

```swift
case speaker
```

## Discussion

This override type is only valid for the [`playAndRecord`](../category-swift.struct/playandrecord.md) category.

## See Also

### Choosing a port override

- [`AVAudioSession.PortOverride.none`](none.md) — A value that indicates not to override the output audio port.
