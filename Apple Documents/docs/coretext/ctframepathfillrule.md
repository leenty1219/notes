---
title: "CTFramePathFillRule"
path: /documentation/coretext/ctframepathfillrule
url: https://developer.apple.com/documentation/coretext/ctframepathfillrule
kind: enum
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFramePathFillRule

*Enumeration*

These constants specify the fill rule used by a frame

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CTFramePathFillRule
```

## Overview

When a path intersects with itself, the client should specify which rule to use for deciding the area of the path.

## Topics

### Enumeration Cases

- [`CTFramePathFillRule.evenOdd`](ctframepathfillrule/evenodd.md) — Paints the area using the even-odd fill rule.
- [`CTFramePathFillRule.windingNumber`](ctframepathfillrule/windingnumber.md) — Paints the area using the nonzero winding number rule.

### Initializers

- [`init(rawValue:)`](ctframepathfillrule/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
