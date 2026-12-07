---
title: "DateFormatter.Style"
path: /documentation/foundation/dateformatter/style
url: https://developer.apple.com/documentation/foundation/dateformatter/style
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# DateFormatter.Style

*Enumeration*

The following constants specify predefined format styles for dates and times.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum Style
```

## Overview

The format for these date and time styles is not exact because they depend on the locale, user preference settings, and the operating system version. Do not use these constants if you want an exact format.

## Topics

### Constants

- [`DateFormatter.Style.none`](style/none.md)
- [`DateFormatter.Style.short`](style/short.md)
- [`DateFormatter.Style.medium`](style/medium.md)
- [`DateFormatter.Style.long`](style/long.md)
- [`DateFormatter.Style.full`](style/full.md)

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

## See Also

### Constants

- [`DateFormatter.Behavior`](behavior.md) — Constants that specify the behavior `NSDateFormatter` should exhibit.
