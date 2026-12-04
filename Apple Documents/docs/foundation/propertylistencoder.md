---
title: "PropertyListEncoder"
path: /documentation/foundation/propertylistencoder
url: https://developer.apple.com/documentation/foundation/propertylistencoder
kind: class
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# PropertyListEncoder

*Class*

An object that encodes instances of data types to a property list.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class PropertyListEncoder
```

## Mentioned in

- [Encoding and Decoding Custom Types](encoding-and-decoding-custom-types.md)

## Topics

### Encoding

- [`init()`](propertylistencoder/init().md) — Creates a new, reusable property list encoder with the default formatting settings.
- [`encode(_:)`](propertylistencoder/encode(__)~916cae.md) — Returns a property list that represents an encoded version of the value you supply.
- [`encode(_:configuration:)`](propertylistencoder/encode(__configuration_)-4biuh~bd64ab.md)
- [`encode(_:configuration:)`](propertylistencoder/encode(__configuration_)-5ee8q~c3fb78.md)

### Customizing Encoding

- [`outputFormat`](propertylistencoder/outputformat.md) — A value that determines which property list format is used during encoding.
- [`userInfo`](propertylistencoder/userinfo.md) — A dictionary you use to customize the encoding process by providing contextual information.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`NetworkEncoder`](../network/networkencoder.md) — A type that conforms to the NetworkEncoder protocol can encode a Encodable object to Data
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`TopLevelEncoder`](../combine/toplevelencoder.md) — A type that defines methods for encoding.

## See Also

### Property Lists

- [`PropertyListDecoder`](propertylistdecoder.md) — An object that decodes instances of data types from a property list.
- [`PropertyListSerialization`](propertylistserialization.md) — An object that converts between a property list and one of several serialized representations.
