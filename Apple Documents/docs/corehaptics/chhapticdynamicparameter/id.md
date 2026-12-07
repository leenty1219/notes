---
title: "CHHapticDynamicParameter.ID"
path: /documentation/corehaptics/chhapticdynamicparameter/id
url: https://developer.apple.com/documentation/corehaptics/chhapticdynamicparameter/id
kind: struct
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+"
---

# CHHapticDynamicParameter.ID

*Structure*

The identifier that reveals the type of property associated with a dynamic parameter.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+

```swift
struct ID
```

## Topics

### Haptic Dynamic Parameter IDs

- [`hapticIntensityControl`](id/hapticintensitycontrol.md) — A dynamic parameter to change the strength of a haptic pattern.
- [`hapticSharpnessControl`](id/hapticsharpnesscontrol.md) — A dynamic parameter to change the sharpness of a haptic pattern.
- [`hapticAttackTimeControl`](id/hapticattacktimecontrol.md) — A dynamic parameter to change the time when a haptic pattern’s intensity begins increasing.
- [`hapticDecayTimeControl`](id/hapticdecaytimecontrol.md) — A dynamic parameter to change the time when a haptic pattern’s intensity begins decreasing.
- [`hapticReleaseTimeControl`](id/hapticreleasetimecontrol.md) — A dynamic parameter to change the time at which to begin fading the haptic pattern.

### Audio Dynamic Parameter IDs

- [`audioBrightnessControl`](id/audiobrightnesscontrol.md) — A dynamic parameter to change the high-frequency content of an audio signal.
- [`audioVolumeControl`](id/audiovolumecontrol.md) — A dynamic parameter to change the volume or loudness of an audio signal.
- [`audioPanControl`](id/audiopancontrol.md) — A dynamic parameter to change the pan of an audio signal.
- [`audioPitchControl`](id/audiopitchcontrol.md) — A dynamic parameter to change the pitch of an audio signal.
- [`audioAttackTimeControl`](id/audioattacktimecontrol.md) — A dynamic parameter to change the time when an audio signal’s amplitude begins increasing.
- [`audioDecayTimeControl`](id/audiodecaytimecontrol.md) — A dynamic parameter to change the time when an audio signal’s amplitude begins decreasing.
- [`audioReleaseTimeControl`](id/audioreleasetimecontrol.md) — A dynamic parameter to change the time when an audio signal begins fading.

### Swift Initializers

- [`init(rawValue:)`](id/init(rawvalue_)~856649.md) — Creates a dynamic property ID from its raw string value.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a Dynamic Parameter

- [`init(parameterID:value:relativeTime:)`](init(parameterid_value_relativetime_)~604065.md) — Creates a dynamic parameter from its ID, value, and start time.
