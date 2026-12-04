---
title: "audioContinuous"
path: /documentation/corehaptics/chhapticevent/eventtype/audiocontinuous
url: https://developer.apple.com/documentation/corehaptics/chhapticevent/eventtype/audiocontinuous
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# audioContinuous

*Type Property*

An audio event with a looped waveform of arbitrary length.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
static let audioContinuous: CHHapticEvent.EventType
```

## Discussion

Continuous audio patterns take the form of lengthier feedback over a period of time. You must provide continuous events with a duration to determine their endpoint.

## See Also

### Enumerating Haptic Types

- [`audioCustom`](audiocustom.md) — An audio event using a waveform that you supply.
- [`hapticTransient`](haptictransient.md) — A brief impulse occurring at a specific point in time, like the feedback from toggling a switch.
- [`hapticContinuous`](hapticcontinuous.md) — A haptic event with a looped waveform of arbitrary length.
