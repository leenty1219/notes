---
title: "SMPTETimeType"
path: /documentation/coreaudiotypes/smptetimetype
url: https://developer.apple.com/documentation/coreaudiotypes/smptetimetype
kind: enum
module: Core Audio Types
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# SMPTETimeType

*Enumeration*

Constants that define SMPTE time types.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
enum SMPTETimeType
```

## Topics

### Constants

- [`SMPTETimeType.type2398`](smptetimetype/type2398.md)
- [`SMPTETimeType.type24`](smptetimetype/type24.md)
- [`SMPTETimeType.type25`](smptetimetype/type25.md)
- [`SMPTETimeType.type2997`](smptetimetype/type2997.md)
- [`SMPTETimeType.type2997Drop`](smptetimetype/type2997drop.md)
- [`SMPTETimeType.type30`](smptetimetype/type30.md)
- [`SMPTETimeType.type30Drop`](smptetimetype/type30drop.md)
- [`SMPTETimeType.type50`](smptetimetype/type50.md)
- [`SMPTETimeType.type5994`](smptetimetype/type5994.md)
- [`SMPTETimeType.type5994Drop`](smptetimetype/type5994drop.md)
- [`SMPTETimeType.type60`](smptetimetype/type60.md)
- [`SMPTETimeType.type60Drop`](smptetimetype/type60drop.md)

### Initializers

- [`init(rawValue:)`](smptetimetype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### SMPTE Time

- [`SMPTETime`](smptetime.md) — A structure that defines an SMPTE time value.
- [`SMPTETimeFlags`](smptetimeflags.md) — A structure that defines SMPTE time flags.
