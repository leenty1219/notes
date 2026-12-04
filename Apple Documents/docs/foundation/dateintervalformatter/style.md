---
title: "DateIntervalFormatter.Style"
path: /documentation/foundation/dateintervalformatter/style
url: https://developer.apple.com/documentation/foundation/dateintervalformatter/style
kind: enum
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# DateIntervalFormatter.Style

*Enumeration*

Formatting styles for individual date and time values.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum Style
```

## Topics

### Constants

- [`DateIntervalFormatter.Style.none`](style/none.md) — No information for the date or time. Use this style when you do not want to include date or time information in the resulting string.
- [`DateIntervalFormatter.Style.short`](style/short.md) — An abbreviated date or time format.
- [`DateIntervalFormatter.Style.medium`](style/medium.md) — A medium length date or time format.
- [`DateIntervalFormatter.Style.long`](style/long.md) — A long length date or time format.
- [`DateIntervalFormatter.Style.full`](style/full.md) — A fully spelled out date or time format.

### Initializers

- [`init(rawValue:)`](style/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
