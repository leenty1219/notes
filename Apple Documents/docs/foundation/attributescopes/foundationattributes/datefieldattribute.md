---
title: "AttributeScopes.FoundationAttributes.DateFieldAttribute"
path: /documentation/foundation/attributescopes/foundationattributes/datefieldattribute
url: https://developer.apple.com/documentation/foundation/attributescopes/foundationattributes/datefieldattribute
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributeScopes.FoundationAttributes.DateFieldAttribute

*Enumeration*

A type for using a date field as an attribute.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen enum DateFieldAttribute
```

## Overview

A date field indicates a portion of a formatted date, such as its year, month, day, hour, or minute.

## Topics

### Enumerations

- [`AttributeScopes.FoundationAttributes.DateFieldAttribute.Field`](datefieldattribute/field.md)

## Relationships

### Conforms To

- [`AttributedStringKey`](../../attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`DecodableAttributedStringKey`](../../decodableattributedstringkey.md) — A protocol that defines how an attribute key decodes its value.
- [`EncodableAttributedStringKey`](../../encodableattributedstringkey.md) — A protocol that defines how an attribute key encodes its value.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Using date attributes

- [`dateField`](datefield.md) — A property for accessing a date field attribute.
