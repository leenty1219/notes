---
title: "ListFormatStyle.ListType"
path: /documentation/foundation/listformatstyle/listtype-swift.enum
url: https://developer.apple.com/documentation/foundation/listformatstyle/listtype-swift.enum
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# ListFormatStyle.ListType

*Enumeration*

A type that describes whether the returned list contains cumulative or alternative elements.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum ListType
```

## Overview

The possible values of a [`listType`](listtype-swift.property.md) are `and` and `or`.

## Topics

### List types

- [`ListFormatStyle.ListType.and`](listtype-swift.enum/and.md) — Specifies an *and* list type.
- [`ListFormatStyle.ListType.or`](listtype-swift.enum/or.md) — Specifies an *or* list type.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Modifying a list format style

- [`width`](width-swift.property.md) — The size of the list.
- [`ListFormatStyle.Width`](width-swift.enum.md) — The type representing the width of a list.
- [`listType`](listtype-swift.property.md) — The type of the list.
- [`locale`](locale.md) — The locale to use when formatting items in the list.
- [`locale(_:)`](locale(__)~845ef4.md) — Modifies the list format style to use the specified locale.
