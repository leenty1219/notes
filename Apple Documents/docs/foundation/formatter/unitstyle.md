---
title: "Formatter.UnitStyle"
path: /documentation/foundation/formatter/unitstyle
url: https://developer.apple.com/documentation/foundation/formatter/unitstyle
kind: enum
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Formatter.UnitStyle

*Enumeration*

Specifies the width of the unit, determining the textual representation.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum UnitStyle
```

## Overview

The unit is represented in the shortest notation available. For example, for English, when formatting “3 pounds”: [`Formatter.UnitStyle.long`](unitstyle/long.md) is “3 pounds”; [`Formatter.UnitStyle.medium`](unitstyle/medium.md) is “3 lb”; [`Formatter.UnitStyle.short`](unitstyle/short.md) is “3#”.

## Topics

### Constants

- [`Formatter.UnitStyle.short`](unitstyle/short.md) — Specifies a short unit style.
- [`Formatter.UnitStyle.medium`](unitstyle/medium.md) — Specifies a medium unit style.
- [`Formatter.UnitStyle.long`](unitstyle/long.md) — Specifies a long unit style.

### Initializers

- [`init(rawValue:)`](unitstyle/init(rawvalue_)~856649.md)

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

- [`Formatter.Context`](context.md) — The formatting context for a formatter.
