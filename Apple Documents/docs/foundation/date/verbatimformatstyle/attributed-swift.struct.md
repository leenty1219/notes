---
title: "Date.VerbatimFormatStyle.Attributed"
path: /documentation/foundation/date/verbatimformatstyle/attributed-swift.struct
url: https://developer.apple.com/documentation/foundation/date/verbatimformatstyle/attributed-swift.struct
kind: struct
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# Date.VerbatimFormatStyle.Attributed

*Structure*

The type preserving attributed variant of this style.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
@dynamicMemberLookup struct Attributed
```

## Overview

This style attributes the formatted date with the `AttributeScopes.FoundationAttributes.DateFormatFieldAttribute`.

## Topics

### Subscripts

- [`subscript(dynamicMember:)`](attributed-swift.struct/subscript(dynamicmember_)-2w8in~7c14b5.md)
- [`subscript(dynamicMember:)`](attributed-swift.struct/subscript(dynamicmember_)-5pl13~58437e.md)

## Relationships

### Conforms To

- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`DiscreteFormatStyle`](../../discreteformatstyle.md) — A format style that transforms a continuous input into a discrete output and provides information about its discretization boundaries.
- [`Encodable`](../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`FormatStyle`](../../formatstyle.md) — A type that converts a given data type into a representation in another type, such as a string.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
