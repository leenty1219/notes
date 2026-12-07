---
title: "NumberFormatter.PadPosition"
path: /documentation/foundation/numberformatter/padposition
url: https://developer.apple.com/documentation/foundation/numberformatter/padposition
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NumberFormatter.PadPosition

*Enumeration*

These constants are used to specify how numbers should be padded. These constants are used by the [`paddingPosition`](paddingposition.md) property.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum PadPosition
```

## Topics

### Constants

- [`NumberFormatter.PadPosition.beforePrefix`](padposition/beforeprefix.md) — Specifies that the padding should occur before the prefix.
- [`NumberFormatter.PadPosition.afterPrefix`](padposition/afterprefix.md) — Specifies that the padding should occur after the prefix.
- [`NumberFormatter.PadPosition.beforeSuffix`](padposition/beforesuffix.md) — Specifies that the padding should occur before the suffix.
- [`NumberFormatter.PadPosition.afterSuffix`](padposition/aftersuffix.md) — Specifies that the padding should occur after the suffix.

### Initializers

- [`init(rawValue:)`](padposition/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`NumberFormatter.Style`](style.md) — The predefined number format styles used by the [`numberStyle`](numberstyle.md) property.
- [`NumberFormatter.Behavior`](behavior.md) — These constants specify the behavior of a number formatter. These constants are returned by the [`defaultFormatterBehavior()`](defaultformatterbehavior().md) class method and the [`formatterBehavior`](formatterbehavior.md) property.
- [`NumberFormatter.RoundingMode`](roundingmode-swift.enum.md) — These constants are used to specify how numbers should be rounded. These constants are used by the [`roundingMode`](roundingmode-swift.property.md) property.
