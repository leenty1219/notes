---
title: "init(item:typeIdentifier:)"
path: /documentation/foundation/nsitemprovider/init(item:typeidentifier:)
url: https://developer.apple.com/documentation/foundation/nsitemprovider/init(item:typeidentifier:)
kind: init
module: Foundation
platforms: "iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# init(item:typeIdentifier:)

*Initializer*

Creates an item provider with an object, according to the item provider type coercion policy.

**Availability:** iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
init(item: (any NSSecureCoding)?, typeIdentifier: String?)
```

## Parameters

- `item`: An object containing the data you want to provide. You may specify `nil` for this parameter and register items and types later.
- `typeIdentifier`: A string that represents the UTI of the item. If `item` is not `nil`, this parameter must not be `nil`.

## Return Value

An item provider for the specified item.

## Discussion

Use this method to initialize an item provider for objects in your app. The item provider registers your object with the specified type. Subsequent requests for that same type return the specified `item`.

## See Also

### Creating an item provider

- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Provides data-backed content from an existing file.
- [`init(contentsOf:contentType:openInPlace:coordinated:visibility:)`](init(contentsof_contenttype_openinplace_coordinated_visibility_)~a57181.md) — Provides data-backed content from an existing file with the specified parameters.
- [`init()`](init().md) — Creates an empty item provider to which you can later register a data or file representation.
- [`init(object:)`](init(object_)~3d51e2.md) — Creates a new item provider, employing a specified object’s type identifiers to specify the data representations eligible for the provider to load.
