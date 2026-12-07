---
title: "AttributeScopes.FoundationAttributes.LinkAttribute"
path: /documentation/foundation/attributescopes/foundationattributes/linkattribute
url: https://developer.apple.com/documentation/foundation/attributescopes/foundationattributes/linkattribute
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributeScopes.FoundationAttributes.LinkAttribute

*Enumeration*

A type for using a link as an attribute.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen enum LinkAttribute
```

## Topics

### Accessing the Attribute Name and Value

- [`name`](linkattribute/name.md) — The name of the link attribute.
- [`value(for:)`](linkattribute/value(for_)~458305.md) — Returns the URL value of the specified object.
- [`AttributeScopes.FoundationAttributes.LinkAttribute.Value`](linkattribute/value.md) — The type of the link attribute’s value.
- [`objectiveCValue(for:)`](linkattribute/objectivecvalue(for_)~f42ca9.md) — Returns an object for a specified URL value.
- [`AttributeScopes.FoundationAttributes.LinkAttribute.ObjectiveCValue`](linkattribute/objectivecvalue.md) — The type of the link attribute’s value when calling it from Objective-C.

### Default Implementations

- [ObjectiveCConvertibleAttributedStringKey Implementations](linkattribute/objectivecconvertibleattributedstringkey-implementations.md)

## Relationships

### Conforms To

- [`AttributedStringKey`](../../attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`DecodableAttributedStringKey`](../../decodableattributedstringkey.md) — A protocol that defines how an attribute key decodes its value.
- [`EncodableAttributedStringKey`](../../encodableattributedstringkey.md) — A protocol that defines how an attribute key encodes its value.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ObjectiveCConvertibleAttributedStringKey`](../../objectivecconvertibleattributedstringkey.md) — A protocol that defines Objective-C interoperability with an attribute key’s value type.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Using URL attributes

- [`imageURL`](imageurl.md) — A property for accessing an image URL attribute.
- [`AttributeScopes.FoundationAttributes.ImageURLAttribute`](imageurlattribute.md) — A type for using an image URL as an attribute.
- [`link`](link.md) — A property for accessing the link attribute.
