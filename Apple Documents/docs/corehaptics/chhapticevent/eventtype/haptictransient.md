---
title: "hapticTransient"
path: /documentation/corehaptics/chhapticevent/eventtype/haptictransient
url: https://developer.apple.com/documentation/corehaptics/chhapticevent/eventtype/haptictransient
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# hapticTransient

*Type Property*

A brief impulse occurring at a specific point in time, like the feedback from toggling a switch.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
static let hapticTransient: CHHapticEvent.EventType
```

## Mentioned in

- [Playing a single-tap haptic pattern](../../playing-a-single-tap-haptic-pattern.md)

## Discussion

Transient events complete on their own, even without a duration.

## See Also

### Enumerating Haptic Types

- [`audioContinuous`](audiocontinuous.md) — An audio event with a looped waveform of arbitrary length.
- [`audioCustom`](audiocustom.md) — An audio event using a waveform that you supply.
- [`hapticContinuous`](hapticcontinuous.md) — A haptic event with a looped waveform of arbitrary length.
