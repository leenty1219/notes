---
title: "CMTimeFlags"
path: /documentation/coremedia/cmtimeflags
url: https://developer.apple.com/documentation/coremedia/cmtimeflags
kind: struct
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeFlags

*Structure*

A structure that defines the flags for a time value.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct CMTimeFlags
```

## Topics

### Properties

- [`valid`](cmtimeflags/valid.md) — A flag that indicates a time is valid.
- [`hasBeenRounded`](cmtimeflags/hasbeenrounded.md) — A flag that indicates a previous time calculation rounded the result.
- [`positiveInfinity`](cmtimeflags/positiveinfinity.md) — A flag that indicates the time is positive infinity.
- [`negativeInfinity`](cmtimeflags/negativeinfinity.md) — A flag that indicates the time is negative infinity.
- [`indefinite`](cmtimeflags/indefinite.md) — A flag that indicates the time is indefinite.
- [`impliedValueFlagsMask`](cmtimeflags/impliedvalueflagsmask.md) — A flag that indicates the time is positive or negative infinity, or indefinite.

### Initializers

- [`init(rawValue:)`](cmtimeflags/init(rawvalue_)~856649.md)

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

### Data Types

- [`CMTime`](cmtime.md) — A structure that represents time.
- [`CMTimeValue`](cmtimevalue.md) — An integer time value.
- [`CMTimeScale`](cmtimescale.md) — An integer timescale.
- [`CMTimeEpoch`](cmtimeepoch.md) — An epoch for a time.
