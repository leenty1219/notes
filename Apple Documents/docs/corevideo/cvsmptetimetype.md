---
title: "CVSMPTETimeType"
path: /documentation/corevideo/cvsmptetimetype
url: https://developer.apple.com/documentation/corevideo/cvsmptetimetype
kind: enum
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CVSMPTETimeType

*Enumeration*

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum CVSMPTETimeType
```

## Topics

### Constants

- [`CVSMPTETimeType.type24`](cvsmptetimetype/type24.md) — 24 frames per second (standard film).
- [`CVSMPTETimeType.type25`](cvsmptetimetype/type25.md) — 25 frames per second (standard PAL).
- [`CVSMPTETimeType.type2997`](cvsmptetimetype/type2997.md) — 29.97 frames per second (standard NTSC).
- [`CVSMPTETimeType.type2997Drop`](cvsmptetimetype/type2997drop.md) — 29.97 drop frame.
- [`CVSMPTETimeType.type30`](cvsmptetimetype/type30.md) — 30 frames per second.
- [`CVSMPTETimeType.type30Drop`](cvsmptetimetype/type30drop.md) — 30 drop frame.
- [`CVSMPTETimeType.type5994`](cvsmptetimetype/type5994.md) — 59.94 frames per second.
- [`CVSMPTETimeType.type60`](cvsmptetimetype/type60.md) — 60 frames per second.

### Initializers

- [`init(rawValue:)`](cvsmptetimetype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Enumerations

- [`CVSMPTETimeFlags`](cvsmptetimeflags.md)
- [`CVTimeFlags`](cvtimeflags.md)
- [`CVTimeStampFlags`](cvtimestampflags.md)
