---
title: "NSSwappedDouble"
path: /documentation/foundation/nsswappeddouble
url: https://developer.apple.com/documentation/foundation/nsswappeddouble
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSSwappedDouble

*Structure*

Opaque structure containing endian-independent `double` value.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct NSSwappedDouble
```

## Overview

The fields of an [`NSSwappedDouble`](nsswappeddouble.md) are private.

## Topics

### Initializers

- [`init()`](nsswappeddouble/init().md)
- [`init(v:)`](nsswappeddouble/init(v_)~506008.md)

### Instance Properties

- [`v`](nsswappeddouble/v.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`NSSwappedFloat`](nsswappedfloat.md) — Opaque type containing an endian-independent `float` value.
- [Byte Order](byte-order-constants.md) — Recognize constants that specify a byte-order format.
