---
title: "AttributedString.LineHeight"
path: /documentation/foundation/attributedstring/lineheight
url: https://developer.apple.com/documentation/foundation/attributedstring/lineheight
kind: struct
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# AttributedString.LineHeight

*Structure*

The line height definition of a paragraph.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct LineHeight
```

## Overview

The line height defines the distance between the baselines of two subsequent lines of text.

## Topics

### Type Properties

- [`loose`](lineheight/loose.md) — Constant line height based on a multiple of the point size that is perceived as loose.
- [`normal`](lineheight/normal.md) — Constant line height based on a multiple of the point size that is perceived as normal.
- [`tight`](lineheight/tight.md) — Constant line height based on a multiple of the point size that is perceived as tight.
- [`variable`](lineheight/variable.md) — Variable line height based on font metrics.

### Type Methods

- [`exact(points:)`](lineheight/exact(points_)~2cbba0.md) — Constant line height based on a fixed total.
- [`leading(increase:)`](lineheight/leading(increase_)~9f7ffc.md) — Constant line height based on point size and a fixed increase.
- [`multiple(factor:)`](lineheight/multiple(factor_)~468a01.md) — Constant line height based on a multiple of the point size.

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
