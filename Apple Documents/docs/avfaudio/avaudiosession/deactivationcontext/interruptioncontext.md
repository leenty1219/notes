---
title: "interruptionContext"
path: /documentation/avfaudio/avaudiosession/deactivationcontext/interruptioncontext
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/deactivationcontext/interruptioncontext
kind: property
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# interruptionContext

*Instance Property*

Context about the interruption that caused deactivation.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
var interruptionContext: AVAudioSession.InterruptionContext? { get }
```

## Mentioned in

- [Handling audio interruptions](../../handling-audio-interruptions.md)

## Discussion

This property is only present when the session was interrupted by another application.

## See Also

### Getting the deactivation details

- [`source`](source.md) — The source of the audio session deactivation.
