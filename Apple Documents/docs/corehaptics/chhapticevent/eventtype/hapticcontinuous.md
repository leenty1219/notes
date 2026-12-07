---
title: "hapticContinuous"
path: /documentation/corehaptics/chhapticevent/eventtype/hapticcontinuous
url: https://developer.apple.com/documentation/corehaptics/chhapticevent/eventtype/hapticcontinuous
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# hapticContinuous

*Type Property*

A haptic event with a looped waveform of arbitrary length.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
static let hapticContinuous: CHHapticEvent.EventType
```

## Discussion

Continuous haptic patterns, like the sustained vibration from a ringtone, take the form of lengthier feedback over a period of time. You must provide continuous events with a duration to determine their endpoint. The maximum duration of a continuous haptic event is 30 seconds.

## See Also

### Enumerating Haptic Types

- [`audioContinuous`](audiocontinuous.md) — An audio event with a looped waveform of arbitrary length.
- [`audioCustom`](audiocustom.md) — An audio event using a waveform that you supply.
- [`hapticTransient`](haptictransient.md) — A brief impulse occurring at a specific point in time, like the feedback from toggling a switch.
