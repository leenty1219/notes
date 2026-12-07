---
title: "NSSwappedFloat"
path: /documentation/foundation/nsswappedfloat
url: https://developer.apple.com/documentation/foundation/nsswappedfloat
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSSwappedFloat

*Structure*

Opaque type containing an endian-independent `float` value.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct NSSwappedFloat
```

## Overview

The fields of an [`NSSwappedFloat`](nsswappedfloat.md) are private.

## Topics

### Initializers

- [`init()`](nsswappedfloat/init().md)
- [`init(v:)`](nsswappedfloat/init(v_)~506008.md)

### Instance Properties

- [`v`](nsswappedfloat/v.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`NSSwappedDouble`](nsswappeddouble.md) — Opaque structure containing endian-independent `double` value.
- [Byte Order](byte-order-constants.md) — Recognize constants that specify a byte-order format.
