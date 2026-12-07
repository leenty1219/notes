---
title: "continuityMicrophone"
path: /documentation/avfaudio/avaudiosession/port/continuitymicrophone
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/port/continuitymicrophone
kind: property
module: AVFAudio
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# continuityMicrophone

*Type Property*

An input from a Continuity Microphone on Apple TV.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static let continuityMicrophone: AVAudioSession.Port
```

## Discussion

A Continuity Microphone is an iOS device that a user trusts to use for audio input on Apple TV.

## See Also

### Getting input ports

- [`builtInMic`](builtinmic.md) — An input from a device’s built-in microphone.
- [`headsetMic`](headsetmic.md) — An input from a wired headset’s built-in microphone.
- [`lineIn`](linein.md) — A line-level input from the dock connector.
