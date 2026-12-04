---
title: "AttributeScopes.FoundationAttributes.ImageURLAttribute"
path: /documentation/foundation/attributescopes/foundationattributes/imageurlattribute
url: https://developer.apple.com/documentation/foundation/attributescopes/foundationattributes/imageurlattribute
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributeScopes.FoundationAttributes.ImageURLAttribute

*Enumeration*

A type for using an image URL as an attribute.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen enum ImageURLAttribute
```

## Topics

### Accessing the Attribute Name and Value

- [`name`](imageurlattribute/name.md) — The name of the image URL attribute.
- [`AttributeScopes.FoundationAttributes.ImageURLAttribute.Value`](imageurlattribute/value.md) — The type of the image URL attribute.

## Relationships

### Conforms To

- [`AttributedStringKey`](../../attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`DecodableAttributedStringKey`](../../decodableattributedstringkey.md) — A protocol that defines how an attribute key decodes its value.
- [`EncodableAttributedStringKey`](../../encodableattributedstringkey.md) — A protocol that defines how an attribute key encodes its value.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Using URL attributes

- [`imageURL`](imageurl.md) — A property for accessing an image URL attribute.
- [`link`](link.md) — A property for accessing the link attribute.
- [`AttributeScopes.FoundationAttributes.LinkAttribute`](linkattribute.md) — A type for using a link as an attribute.
