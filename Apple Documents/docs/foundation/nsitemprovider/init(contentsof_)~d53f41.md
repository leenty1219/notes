---
title: "init(contentsOf:)"
path: /documentation/foundation/nsitemprovider/init(contentsof:)
url: https://developer.apple.com/documentation/foundation/nsitemprovider/init(contentsof:)
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(contentsOf:)

*Initializer*

Provides data-backed content from an existing file.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init?(contentsOf fileURL: URL!)
```

## Parameters

- `fileURL`: The URL of the file to use for the item provider’s data. The item provider uses the filename extension to determine the universal type identifier for the associated data.

## Return Value

An item provider for the specified file, or `nil` if an error occurs.

## Discussion

The system uses the URL’s filename extension to select an appropriate universal type identifier. If the system can’t determine a specific universal type identifier based on the filename extension, it assigns the `public.data` universal type identifier for the file.

## See Also

### Related Documentation

- [App Extension Programming Guide](https://developer.apple.com/library/archive/documentation/General/Conceptual/ExtensibilityPG/index.html#//apple_ref/doc/uid/TP40014214)

### Creating an item provider

- [`init(contentsOf:contentType:openInPlace:coordinated:visibility:)`](init(contentsof_contenttype_openinplace_coordinated_visibility_)~a57181.md) — Provides data-backed content from an existing file with the specified parameters.
- [`init(item:typeIdentifier:)`](init(item_typeidentifier_)~dc39de.md) — Creates an item provider with an object, according to the item provider type coercion policy. *(deprecated)*
- [`init()`](init().md) — Creates an empty item provider to which you can later register a data or file representation.
- [`init(object:)`](init(object_)~3d51e2.md) — Creates a new item provider, employing a specified object’s type identifiers to specify the data representations eligible for the provider to load.
