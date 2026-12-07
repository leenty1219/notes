---
title: "init(contentsOf:contentType:openInPlace:coordinated:visibility:)"
path: /documentation/foundation/nsitemprovider/init(contentsof:contenttype:openinplace:coordinated:visibility:)
url: https://developer.apple.com/documentation/foundation/nsitemprovider/init(contentsof:contenttype:openinplace:coordinated:visibility:)
kind: init
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(contentsOf:contentType:openInPlace:coordinated:visibility:)

*Initializer*

Provides data-backed content from an existing file with the specified parameters.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
convenience init(contentsOf fileURL: URL, contentType: UTType?, openInPlace: Bool = false, coordinated: Bool = false, visibility: NSItemProviderRepresentationVisibility = .all)
```

## Parameters

- `fileURL`: The URL of the file to use for the item provider’s data.
- `contentType`: The content type of the specified file.
- `openInPlace`: `true` if the system opens the file in place.
- `coordinated`: `true` if the returned file must be accessed using [`NSFileCoordinator`](../nsfilecoordinator.md).
- `visibility`: The [`NSItemProviderRepresentationVisibility`](../nsitemproviderrepresentationvisibility.md) setting the system uses to identify which processes can see this content.

## Discussion

If [`openInPlace`](../nsitemproviderfileoptions/openinplace.md) is set to `false`, the system copies the file provided before the load handler returns.

## See Also

### Creating an item provider

- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Provides data-backed content from an existing file.
- [`init(item:typeIdentifier:)`](init(item_typeidentifier_)~dc39de.md) — Creates an item provider with an object, according to the item provider type coercion policy. *(deprecated)*
- [`init()`](init().md) — Creates an empty item provider to which you can later register a data or file representation.
- [`init(object:)`](init(object_)~3d51e2.md) — Creates a new item provider, employing a specified object’s type identifiers to specify the data representations eligible for the provider to load.
