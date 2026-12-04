---
title: "ListFormatStyle.Width"
path: /documentation/foundation/listformatstyle/width-swift.enum
url: https://developer.apple.com/documentation/foundation/listformatstyle/width-swift.enum
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# ListFormatStyle.Width

*Enumeration*

The type representing the width of a list.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum Width
```

## Overview

The possible values of a [`width`](width-swift.property.md) are `standard`, `short`, and `narrow`.

## Topics

### Widths

- [`ListFormatStyle.Width.standard`](width-swift.enum/standard.md) — Specifies a standard list style.
- [`ListFormatStyle.Width.short`](width-swift.enum/short.md) — Specifies a short list style.
- [`ListFormatStyle.Width.narrow`](width-swift.enum/narrow.md) — Specifies a narrow list style, the shortest list style.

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
- [`listType`](listtype-swift.property.md) — The type of the list.
- [`ListFormatStyle.ListType`](listtype-swift.enum.md) — A type that describes whether the returned list contains cumulative or alternative elements.
- [`locale`](locale.md) — The locale to use when formatting items in the list.
- [`locale(_:)`](locale(__)~845ef4.md) — Modifies the list format style to use the specified locale.
