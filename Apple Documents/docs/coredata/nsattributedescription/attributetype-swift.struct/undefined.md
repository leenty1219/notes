---
title: "undefined"
path: /documentation/coredata/nsattributedescription/attributetype-swift.struct/undefined
url: https://developer.apple.com/documentation/coredata/nsattributedescription/attributetype-swift.struct/undefined
kind: property
module: Core Data
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# undefined

*Type Property*

An attribute that doesn’t have an explicit type.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
static let undefined: NSAttributeDescription.AttributeType
```

## Discussion

Use this attribute type with transient attributues only. Core Data manages the attribute’s value and registers the necessary undo and redo actions.

## See Also

### Attribute Types

- [`binaryData`](binarydata.md) — An attribute that stores binary data.
- [`boolean`](boolean.md) — An attribute that stores a Boolean value.
- [`composite`](composite.md) — An attribute that derives its value by composing other attributes.
- [`date`](date.md) — An attribute that stores a date.
- [`decimal`](decimal.md) — An attribute that stores a decimal value.
- [`double`](double.md) — An attribute that stores a double value.
- [`float`](float.md) — An attribute that stores a float value.
- [`integer16`](integer16.md) — An attribute that stores a 16-bit signed integer value.
- [`integer32`](integer32.md) — An attribute that stores a 32-bit signed integer value.
- [`integer64`](integer64.md) — An attribute that stores a 64-bit signed integer value.
- [`objectID`](objectid.md) — An attribute that stores a managed object’s ID.
- [`string`](string.md) — An attribute that stores a string.
- [`transformable`](transformable.md) — An attribute that uses a value transformer to derive its value.
- [`uri`](uri.md) — An attribute that stores a uniform resource identifier.
- [`uuid`](uuid.md) — An attribute that stores a universally unique identifier.
