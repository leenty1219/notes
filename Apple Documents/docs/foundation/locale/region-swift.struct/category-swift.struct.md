---
title: "Locale.Region.Category"
path: /documentation/foundation/locale/region-swift.struct/category-swift.struct
url: https://developer.apple.com/documentation/foundation/locale/region-swift.struct/category-swift.struct
kind: struct
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# Locale.Region.Category

*Structure*

Categories of a region. See https://www.unicode.org/reports/tr35/tr35-35/tr35-info.html#Territory_Data

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct Category
```

## Topics

### Type Properties

- [`continent`](category-swift.struct/continent.md) — Category representing a continent, regions contained directly by world.
- [`grouping`](category-swift.struct/grouping.md) — Category representing a grouping, regions that has a well defined membership.
- [`subcontinent`](category-swift.struct/subcontinent.md) — Category representing a sub-continent, regions contained directly by a continent.
- [`territory`](category-swift.struct/territory.md) — Category representing a territory.
- [`world`](category-swift.struct/world.md) — Category representing the whold world.

## Relationships

### Conforms To

- [`CustomDebugStringConvertible`](../../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`Decodable`](../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
