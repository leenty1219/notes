---
title: "PersonNameComponents.FormatStyle.Style"
path: /documentation/foundation/personnamecomponents/formatstyle/style-swift.enum
url: https://developer.apple.com/documentation/foundation/personnamecomponents/formatstyle/style-swift.enum
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# PersonNameComponents.FormatStyle.Style

*Enumeration*

The type that represents the style of the formatted result.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum Style
```

## Overview

The style type describes a length of the string representation of the name. The available values are [`PersonNameComponents.FormatStyle.Style.long`](style-swift.enum/long.md), [`PersonNameComponents.FormatStyle.Style.medium`](style-swift.enum/medium.md), [`PersonNameComponents.FormatStyle.Style.short`](style-swift.enum/short.md), and [`PersonNameComponents.FormatStyle.Style.abbreviated`](style-swift.enum/abbreviated.md).

## Topics

### Enumeration Cases

- [`PersonNameComponents.FormatStyle.Style.abbreviated`](style-swift.enum/abbreviated.md) — Specifies an abbreviated person name components style.
- [`PersonNameComponents.FormatStyle.Style.long`](style-swift.enum/long.md) — Specifies a long person name components style.
- [`PersonNameComponents.FormatStyle.Style.medium`](style-swift.enum/medium.md) — Specifies a medium person name components style.
- [`PersonNameComponents.FormatStyle.Style.short`](style-swift.enum/short.md) — Specifies a short person name components style.

## Relationships

### Conforms To

- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Modifying a Format Style

- [`style`](style-swift.property.md) — Specifies the style of the formatted result.
- [`locale`](locale.md) — The locale to use when formatting the person name components.
- [`attributed`](attributed.md) — The style used to create a locale-aware attributed string representation of an instance of person name components.
- [`locale(_:)`](locale(__)~845ef4.md) — Modifies the person name components format style to use the specified locale.
