---
title: "CVSMPTETimeFlags"
path: /documentation/corevideo/cvsmptetimeflags
url: https://developer.apple.com/documentation/corevideo/cvsmptetimeflags
kind: struct
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CVSMPTETimeFlags

*Structure*

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
struct CVSMPTETimeFlags
```

## Topics

### Constants

- [`running`](cvsmptetimeflags/running.md) — Time is running.
- [`valid`](cvsmptetimeflags/valid.md) — The full time is valid.

### Initializers

- [`init(rawValue:)`](cvsmptetimeflags/init(rawvalue_)~856649.md)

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

### Enumerations

- [`CVSMPTETimeType`](cvsmptetimetype.md)
- [`CVTimeFlags`](cvtimeflags.md)
- [`CVTimeStampFlags`](cvtimestampflags.md)
