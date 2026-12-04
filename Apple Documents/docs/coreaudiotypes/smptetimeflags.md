---
title: "SMPTETimeFlags"
path: /documentation/coreaudiotypes/smptetimeflags
url: https://developer.apple.com/documentation/coreaudiotypes/smptetimeflags
kind: struct
module: Core Audio Types
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# SMPTETimeFlags

*Structure*

A structure that defines SMPTE time flags.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
struct SMPTETimeFlags
```

## Topics

### Initializers

- [`init(rawValue:)`](smptetimeflags/init(rawvalue_)~856649.md)

### Type Properties

- [`running`](smptetimeflags/running.md)
- [`valid`](smptetimeflags/valid.md)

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

### SMPTE Time

- [`SMPTETime`](smptetime.md) — A structure that defines an SMPTE time value.
- [`SMPTETimeType`](smptetimetype.md) — Constants that define SMPTE time types.
