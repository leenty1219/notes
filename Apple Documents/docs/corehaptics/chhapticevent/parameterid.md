---
title: "CHHapticEvent.ParameterID"
path: /documentation/corehaptics/chhapticevent/parameterid
url: https://developer.apple.com/documentation/corehaptics/chhapticevent/parameterid
kind: struct
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+"
---

# CHHapticEvent.ParameterID

*Structure*

An identifier for an event parameter.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+

```swift
struct ParameterID
```

## Mentioned in

- [Representing haptic patterns in AHAP files](../representing-haptic-patterns-in-ahap-files.md)

## Discussion

Specify event parameters when creating a haptic or audio event. The combination of parameters determines the event’s character.

## Topics

### Haptic Event Parameter IDs

- [`hapticIntensity`](parameterid/hapticintensity.md) — The strength of a haptic event.
- [`hapticSharpness`](parameterid/hapticsharpness.md) — The feel of a haptic event.
- [`attackTime`](parameterid/attacktime.md) — The time at which a haptic pattern’s intensity begins increasing.
- [`decayTime`](parameterid/decaytime.md) — The time at which a haptic pattern’s intensity begins decreasing.
- [`releaseTime`](parameterid/releasetime.md) — The time at which to begin fading the haptic pattern.
- [`sustained`](parameterid/sustained.md) — A Boolean value that indicates whether to sustain a haptic event for its specified duration.

### Audio Event Parameter IDs

- [`audioVolume`](parameterid/audiovolume.md) — The volume of an audio event.
- [`audioPan`](parameterid/audiopan.md) — The stereo panning of an audio event.
- [`audioPitch`](parameterid/audiopitch.md) — The pitch of an audio event.
- [`audioBrightness`](parameterid/audiobrightness.md) — The high-frequency content of an audio event.

### Swift Initializers

- [`init(rawValue:)`](parameterid/init(rawvalue_)~856649.md) — Creates the identifier of a haptic event parameter with the specified string value.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring Haptic Events

- [`eventParameters`](eventparameters.md) — An array of event parameters, possibly empty.
- [`relativeTime`](relativetime.md) — The start time of the event, relative to other events in the same pattern.
- [`duration`](duration.md) — The duration of the haptic event.
