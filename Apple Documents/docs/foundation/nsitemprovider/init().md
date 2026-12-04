---
title: "init()"
path: /documentation/foundation/nsitemprovider/init()
url: https://developer.apple.com/documentation/foundation/nsitemprovider/init()
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init()

*Initializer*

Creates an empty item provider to which you can later register a data or file representation.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init()
```

## See Also

### Creating an item provider

- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Provides data-backed content from an existing file.
- [`init(contentsOf:contentType:openInPlace:coordinated:visibility:)`](init(contentsof_contenttype_openinplace_coordinated_visibility_)~a57181.md) — Provides data-backed content from an existing file with the specified parameters.
- [`init(item:typeIdentifier:)`](init(item_typeidentifier_)~dc39de.md) — Creates an item provider with an object, according to the item provider type coercion policy. *(deprecated)*
- [`init(object:)`](init(object_)~3d51e2.md) — Creates a new item provider, employing a specified object’s type identifiers to specify the data representations eligible for the provider to load.
