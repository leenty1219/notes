---
title: "AVVariantPreferences"
path: /documentation/avfoundation/avvariantpreferences
url: https://developer.apple.com/documentation/avfoundation/avvariantpreferences
kind: struct
module: AVFoundation
platforms: "iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 7.4+"
---

# AVVariantPreferences

*Structure*

Defines the preferences the player item uses when selecting variant playlists.

**Availability:** iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 7.4+

```swift
struct AVVariantPreferences
```

## Topics

### Preference settings

- [`scalabilityToLosslessAudio`](avvariantpreferences/scalabilitytolosslessaudio.md) — A preference that indicates the player item supports variant playlists that contain losslessly encoded audio when sufficient bandwidth is available.

### Initializers

- [`init(rawValue:)`](avvariantpreferences/init(rawvalue_)~856649.md) — Creates a variant preferences structure with an integer value.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Setting variant behavior

- [`variantPreferences`](avplayeritem/variantpreferences.md) — The preferences the player item uses when selecting variant playlists.
- [`startsOnFirstEligibleVariant`](avplayeritem/startsonfirsteligiblevariant.md) — A Boolean value that indicates whether playback starts with the first eligible variant that appears in the stream’s main playlist.
