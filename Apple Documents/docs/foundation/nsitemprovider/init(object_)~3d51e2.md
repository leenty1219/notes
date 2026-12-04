---
title: "init(object:)"
path: /documentation/foundation/nsitemprovider/init(object:)
url: https://developer.apple.com/documentation/foundation/nsitemprovider/init(object:)
kind: init
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# init(object:)

*Initializer*

Creates a new item provider, employing a specified object’s type identifiers to specify the data representations eligible for the provider to load.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
convenience init(object: any NSItemProviderWriting)
```

## Parameters

- `object`: An object containing the data you want to provide.

## See Also

### Creating an item provider

- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Provides data-backed content from an existing file.
- [`init(contentsOf:contentType:openInPlace:coordinated:visibility:)`](init(contentsof_contenttype_openinplace_coordinated_visibility_)~a57181.md) — Provides data-backed content from an existing file with the specified parameters.
- [`init(item:typeIdentifier:)`](init(item_typeidentifier_)~dc39de.md) — Creates an item provider with an object, according to the item provider type coercion policy. *(deprecated)*
- [`init()`](init().md) — Creates an empty item provider to which you can later register a data or file representation.
