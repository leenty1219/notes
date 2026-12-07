---
title: "decimal"
path: /documentation/coredata/nsattributedescription/attributetype-swift.struct/decimal
url: https://developer.apple.com/documentation/coredata/nsattributedescription/attributetype-swift.struct/decimal
kind: property
module: Core Data
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# decimal

*Type Property*

An attribute that stores a decimal value.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
static let decimal: NSAttributeDescription.AttributeType
```

## Discussion

Use instances of [`NSDecimalNumber`](../../../foundation/nsdecimalnumber.md) when reading and writing attributes of this type.

## See Also

### Attribute Types

- [`binaryData`](binarydata.md) — An attribute that stores binary data.
- [`boolean`](boolean.md) — An attribute that stores a Boolean value.
- [`composite`](composite.md) — An attribute that derives its value by composing other attributes.
- [`date`](date.md) — An attribute that stores a date.
- [`double`](double.md) — An attribute that stores a double value.
- [`float`](float.md) — An attribute that stores a float value.
- [`integer16`](integer16.md) — An attribute that stores a 16-bit signed integer value.
- [`integer32`](integer32.md) — An attribute that stores a 32-bit signed integer value.
- [`integer64`](integer64.md) — An attribute that stores a 64-bit signed integer value.
- [`objectID`](objectid.md) — An attribute that stores a managed object’s ID.
- [`string`](string.md) — An attribute that stores a string.
- [`transformable`](transformable.md) — An attribute that uses a value transformer to derive its value.
- [`undefined`](undefined.md) — An attribute that doesn’t have an explicit type.
- [`uri`](uri.md) — An attribute that stores a uniform resource identifier.
- [`uuid`](uuid.md) — An attribute that stores a universally unique identifier.
