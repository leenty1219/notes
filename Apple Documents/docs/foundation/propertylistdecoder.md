---
title: "PropertyListDecoder"
path: /documentation/foundation/propertylistdecoder
url: https://developer.apple.com/documentation/foundation/propertylistdecoder
kind: class
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# PropertyListDecoder

*Class*

An object that decodes instances of data types from a property list.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class PropertyListDecoder
```

## Topics

### Decoding

- [`init()`](propertylistdecoder/init().md) — Creates a new, reusable property list decoder.
- [`decode(_:from:)`](propertylistdecoder/decode(__from_)~4b90f4.md) — Returns a value of the specified type by decoding a property list using the default property list format.

### Customizing Decoding

- [`decode(_:from:format:)`](propertylistdecoder/decode(__from_format_)~ff7e4e.md) — Returns a value of the specified type by decoding a property list using the supplied format.
- [`userInfo`](propertylistdecoder/userinfo.md) — A dictionary you use to customize decoding by providing contextual information.

### Instance Methods

- [`decode(_:from:configuration:)`](propertylistdecoder/decode(__from_configuration_)-1m1ya~63d8c1.md)
- [`decode(_:from:configuration:)`](propertylistdecoder/decode(__from_configuration_)-62fzt~a41ac8.md)
- [`decode(_:from:format:configuration:)`](propertylistdecoder/decode(__from_format_configuration_)-1frbk~6bb067.md)
- [`decode(_:from:format:configuration:)`](propertylistdecoder/decode(__from_format_configuration_)-2epy4~ed6e6f.md)

### Type Aliases

- [`PropertyListDecoder.PropertyListFormat`](propertylistdecoder/propertylistformat.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`NetworkDecoder`](../network/networkdecoder.md) — A type that conforms to the NetworkEncoder protocol can decode data to an Encodable object
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`TopLevelDecoder`](../combine/topleveldecoder.md) — A type that defines methods for decoding.

## See Also

### Property Lists

- [`PropertyListEncoder`](propertylistencoder.md) — An object that encodes instances of data types to a property list.
- [`PropertyListSerialization`](propertylistserialization.md) — An object that converts between a property list and one of several serialized representations.
