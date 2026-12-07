---
title: "loadItem(forTypeIdentifier:options:completionHandler:)"
path: /documentation/foundation/nsitemprovider/loaditem(fortypeidentifier:options:completionhandler:)
url: https://developer.apple.com/documentation/foundation/nsitemprovider/loaditem(fortypeidentifier:options:completionhandler:)
kind: method
module: Foundation
platforms: "iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# loadItem(forTypeIdentifier:options:completionHandler:)

*Instance Method*

Loads the item’s data and coerces it to the specified type.

**Availability:** iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
func loadItem(forTypeIdentifier typeIdentifier: String, options: [AnyHashable : Any]? = nil, completionHandler: NSItemProvider.CompletionHandler? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func loadItem(forTypeIdentifier typeIdentifier: String, options: [AnyHashable : Any]? = nil) async throws -> any NSSecureCoding
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `typeIdentifier`: A string that represents the desired UTI.
- `options`: A dictionary of keys and values that provide information about the item, such as the size of an image. (See [`NSItemProviderPreferredImageSizeKey`](../nsitemproviderpreferredimagesizekey.md) for a key you can use.)
- `completionHandler`: A completion handler block to execute with the results. For information about the format of this block, see [`NSItemProvider.CompletionHandler`](completionhandler.md).

## Discussion

Call this method when you want to retrieve the item provider’s data. If the item provider object is able to provide data in the requested type, it does so and asynchronously executes your `completionHandler` block with the results. The block may be executed on a background thread.

The type information for the first parameter of your `completionHandler` block should be set to the class of the expected type. For example, when requesting text data, you might set the type of the first parameter to [`NSString`](../nsstring.md) or [`NSAttributedString`](../nsattributedstring.md). An item provider can perform simple type conversions of the data to the class you specify, such as from [`NSURL`](../nsurl.md) to [`NSData`](../nsdata.md) or [`FileWrapper`](../filewrapper.md), or from [`NSData`](../nsdata.md) to [`UIImage`](../../uikit/uiimage.md) (in iOS) or [`NSImage`](../../appkit/nsimage.md) (in macOS). If the data could not be retrieved or coerced to the specified class, an error is passed to the completion block’s.

## See Also

### Loading the provider’s contents

- [`loadDataRepresentation(forTypeIdentifier:completionHandler:)`](loaddatarepresentation(fortypeidentifier_completionhandler_)~906545.md) — Asynchronously copies the provided, typed data into a generic data object, returning a progress object.
- [`loadDataRepresentation(for:completionHandler:)`](loaddatarepresentation(for_completionhandler_)~8c2390.md) — Asynchronously copies the universal type data into a generic data object, returning a progress object.
- [`loadFileRepresentation(forTypeIdentifier:completionHandler:)`](loadfilerepresentation(fortypeidentifier_completionhandler_)~4bfe87.md) — Asynchronously writes a copy of the provided, typed data to a temporary file, returning a progress object.
- [`loadFileRepresentation(for:openInPlace:completionHandler:)`](loadfilerepresentation(for_openinplace_completionhandler_)~2b8d24.md) — Asynchronously writes a copy of the universal type data to a temporary file, returning a progress object.
- [`loadInPlaceFileRepresentation(forTypeIdentifier:completionHandler:)`](loadinplacefilerepresentation(fortypeidentifier_completionhandler_)~e04b9d.md) — Asynchronously opens a file in place, if possible, returning a progress object.
- [`loadObject(ofClass:completionHandler:)`](loadobject(ofclass_completionhandler_)-8ak5d~1f3f46.md) — Asynchronously loads an object of a specified class to an item provider, returning a progress object.
- [`loadObject(ofClass:completionHandler:)`](loadobject(ofclass_completionhandler_)-6pysm~562609.md) — Asynchronously loads an object of a specified class to an item provider, returning a progress object.
- [`loadTransferable(type:completionHandler:)`](loadtransferable(type_completionhandler_)~8d9eca.md) — Asynchronously loads an object of a specified transferable type to an item provider, returning a progress object.
