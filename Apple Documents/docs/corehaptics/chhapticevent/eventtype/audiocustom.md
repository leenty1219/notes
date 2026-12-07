---
title: "audioCustom"
path: /documentation/corehaptics/chhapticevent/eventtype/audiocustom
url: https://developer.apple.com/documentation/corehaptics/chhapticevent/eventtype/audiocustom
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# audioCustom

*Type Property*

An audio event using a waveform that you supply.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
static let audioCustom: CHHapticEvent.EventType
```

## Discussion

Custom waveforms behave like transient events, with no looping.

## See Also

### Enumerating Haptic Types

- [`audioContinuous`](audiocontinuous.md) — An audio event with a looped waveform of arbitrary length.
- [`hapticTransient`](haptictransient.md) — A brief impulse occurring at a specific point in time, like the feedback from toggling a switch.
- [`hapticContinuous`](hapticcontinuous.md) — A haptic event with a looped waveform of arbitrary length.
