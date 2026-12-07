---
title: "AudioTimeStampFlags"
path: /documentation/coreaudiotypes/audiotimestampflags
url: https://developer.apple.com/documentation/coreaudiotypes/audiotimestampflags
kind: struct
module: Core Audio Types
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# AudioTimeStampFlags

*Structure*

A structure that represents flags for a timestamp.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
struct AudioTimeStampFlags
```

## Topics

### Initializers

- [`init(rawValue:)`](audiotimestampflags/init(rawvalue_)~856649.md) — Creates a flag with an unsigned-integer value.

### Type Properties

- [`hostTimeValid`](audiotimestampflags/hosttimevalid.md) — A flag that indicates that the host time is valid.
- [`rateScalarValid`](audiotimestampflags/ratescalarvalid.md) — A flag that indicates that the rate scalar is valid.
- [`sampleHostTimeValid`](audiotimestampflags/samplehosttimevalid.md) — A flag that indicates that the sample frame time and the host time are valid.
- [`sampleTimeValid`](audiotimestampflags/sampletimevalid.md) — A flag that indicates that the sample frame time is valid.
- [`smpteTimeValid`](audiotimestampflags/smptetimevalid.md) — A flag that indicates that the SMPTE time is valid.
- [`wordClockTimeValid`](audiotimestampflags/wordclocktimevalid.md) — A flag that indicates that the word clock time is valid.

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

### Audio Time

- [`AudioTimeStamp`](audiotimestamp.md) — A structure that represents a timestamp value.
