---
title: "AudioChannelFlags"
path: /documentation/coreaudiotypes/audiochannelflags
url: https://developer.apple.com/documentation/coreaudiotypes/audiochannelflags
kind: struct
module: Core Audio Types
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# AudioChannelFlags

*Structure*

Constants that define the audio channel flags of an audio channel description.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
struct AudioChannelFlags
```

## Topics

### Flags

- [`meters`](audiochannelflags/meters.md) — A flag that indicates that unit values are in meters.
- [`rectangularCoordinates`](audiochannelflags/rectangularcoordinates.md) — A flag that indicates the channel uses the speaker position’s cartesian coordinates.
- [`sphericalCoordinates`](audiochannelflags/sphericalcoordinates.md) — A flag that indicates the channel uses the speaker position’s spherical coordinates.

### Initializers

- [`init(rawValue:)`](audiochannelflags/init(rawvalue_)~856649.md) — Creates a audio channel flags structure with a unsigned integer value.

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

### Accessing the Data

- [`mChannelFlags`](audiochanneldescription/mchannelflags.md) — The audio channel flags that indicate how to interpret the channel coordinates.
- [`mChannelLabel`](audiochanneldescription/mchannellabel.md) — A label that describes the audio channel.
- [`mCoordinates`](audiochanneldescription/mcoordinates.md) — The coordinates that specify a precise speaker location.
- [`AudioChannelLabel`](audiochannellabel.md) — Identifies how an audio data channel is to be used.
- [Audio Channel Coordinates](audio-channel-coordinates.md) — Used in the `mChannelFlags` field of an [`AudioChannelDescription`](audiochanneldescription.md) structure.
- [Audio Channel Labels](audio-channel-labels.md) — Channel labels for use in the `mChannelLabel` field of an [`AudioChannelDescription`](audiochanneldescription.md) structure.
