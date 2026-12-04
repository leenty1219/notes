---
title: "registerItem(forTypeIdentifier:loadHandler:)"
path: /documentation/foundation/nsitemprovider/registeritem(fortypeidentifier:loadhandler:)
url: https://developer.apple.com/documentation/foundation/nsitemprovider/registeritem(fortypeidentifier:loadhandler:)
kind: method
module: Foundation
platforms: "iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# registerItem(forTypeIdentifier:loadHandler:)

*Instance Method*

Lazily registers an item, according to the item provider type coercion policy.

**Availability:** iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
func registerItem(forTypeIdentifier typeIdentifier: String, loadHandler: @escaping NSItemProvider.LoadHandler)
```

## Parameters

- `typeIdentifier`: A string that represents the desired UTI.
- `loadHandler`: A block capable of returning the data item as the specified type. For information about implementing this block, see [`NSItemProvider.LoadHandler`](loadhandler.md).

## Discussion

Use this method to register blocks that can take the item provider’s file or data object and convert it to a specific data format. Your `loadHandler` block is executed when a client passes the same `typeIdentifier` string to the [`loadItem(forTypeIdentifier:options:completionHandler:)`](loaditem(fortypeidentifier_options_completionhandler_)~41517a.md) method. In the implementation of your block, coerce the data to the specified type and call the provided completion handler. You must call the completion handler, either with the requested data or with an error.

Item providers know how to coerce known types of objects, such as images or strings. Use this method to register blocks to coerce your custom data types.

## See Also

### Registering data

- [`registerDataRepresentation(forTypeIdentifier:visibility:loadHandler:)`](registerdatarepresentation(fortypeidentifier_visibility_loadhandler_)~44bb0b.md) — Registers a data-backed representation for an item, specifiying item visibility and a load handler.
- [`registerDataRepresentation(for:visibility:loadHandler:)`](registerdatarepresentation(for_visibility_loadhandler_)~107a9d.md) — Registers a data-backed representation for an item, specifiying item visibility and a load handler.
