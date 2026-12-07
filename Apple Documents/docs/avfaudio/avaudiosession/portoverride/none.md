---
title: "AVAudioSession.PortOverride.none"
path: /documentation/avfaudio/avaudiosession/portoverride/none
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/portoverride/none
kind: case
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.PortOverride.none

*Case*

A value that indicates not to override the output audio port.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
case none
```

## Discussion

Use this option to route audio to the system default outputs for the current category and mode.

## See Also

### Choosing a port override

- [`AVAudioSession.PortOverride.speaker`](speaker.md) — A value that indicates to override the current inputs and outputs, and route audio to the built-in speaker and microphone.
