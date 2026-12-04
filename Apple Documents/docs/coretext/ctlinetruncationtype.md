---
title: "CTLineTruncationType"
path: /documentation/coretext/ctlinetruncationtype
url: https://developer.apple.com/documentation/coretext/ctlinetruncationtype
kind: enum
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTLineTruncationType

*Enumeration*

Truncation types required by the [`CTLineCreateTruncatedLine(_:_:_:_:)`](ctlinecreatetruncatedline(________)~9bac1a.md) function to tell the truncation engine which type of truncation is being requested.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CTLineTruncationType
```

## Topics

### Constants

- [`CTLineTruncationType.start`](ctlinetruncationtype/start.md)
- [`CTLineTruncationType.end`](ctlinetruncationtype/end.md)
- [`CTLineTruncationType.middle`](ctlinetruncationtype/middle.md)

### Initializers

- [`init(rawValue:)`](ctlinetruncationtype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
