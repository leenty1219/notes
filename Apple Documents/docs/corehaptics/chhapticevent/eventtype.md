---
title: "CHHapticEvent.EventType"
path: /documentation/corehaptics/chhapticevent/eventtype
url: https://developer.apple.com/documentation/corehaptics/chhapticevent/eventtype
kind: struct
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+"
---

# CHHapticEvent.EventType

*Structure*

The types of audio and haptic event waveforms.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+

```swift
struct EventType
```

## Mentioned in

- [Representing haptic patterns in AHAP files](../representing-haptic-patterns-in-ahap-files.md)

## Topics

### Specifying a Type

- [`init(rawValue:)`](eventtype/init(rawvalue_)~856649.md) — Initializes an event type from a raw string value.

### Enumerating Haptic Types

- [`audioContinuous`](eventtype/audiocontinuous.md) — An audio event with a looped waveform of arbitrary length.
- [`audioCustom`](eventtype/audiocustom.md) — An audio event using a waveform that you supply.
- [`hapticTransient`](eventtype/haptictransient.md) — A brief impulse occurring at a specific point in time, like the feedback from toggling a switch.
- [`hapticContinuous`](eventtype/hapticcontinuous.md) — A haptic event with a looped waveform of arbitrary length.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Categorizing Haptic Events

- [`type`](type.md) — The type of the haptic event.
