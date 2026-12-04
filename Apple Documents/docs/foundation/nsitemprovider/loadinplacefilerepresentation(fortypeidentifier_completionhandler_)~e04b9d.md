---
title: "loadInPlaceFileRepresentation(forTypeIdentifier:completionHandler:)"
path: /documentation/foundation/nsitemprovider/loadinplacefilerepresentation(fortypeidentifier:completionhandler:)
url: https://developer.apple.com/documentation/foundation/nsitemprovider/loadinplacefilerepresentation(fortypeidentifier:completionhandler:)
kind: method
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# loadInPlaceFileRepresentation(forTypeIdentifier:completionHandler:)

*Instance Method*

Asynchronously opens a file in place, if possible, returning a progress object.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
func loadInPlaceFileRepresentation(forTypeIdentifier typeIdentifier: String, completionHandler: @escaping @Sendable (URL?, Bool, (any Error)?) -> Void) -> Progress
```

## Discussion

The system sets the `isInPlace` parameter to [`true`](../../swift/true.md) if the system successfully opened the file in place, or [`false`](../../swift/false.md) if it made a local copy. In either case, you must access the returned [`URL`](../url.md) using an [`NSFileCoordinator`](../nsfilecoordinator.md) object.

If the system created a local copy of a file, it will be automatically deleted after your file coordinator relinquishes its read access to the file.

## See Also

### Loading the provider’s contents

- [`loadItem(forTypeIdentifier:options:completionHandler:)`](loaditem(fortypeidentifier_options_completionhandler_)~41517a.md) — Loads the item’s data and coerces it to the specified type. *(deprecated)*
- [`loadDataRepresentation(forTypeIdentifier:completionHandler:)`](loaddatarepresentation(fortypeidentifier_completionhandler_)~906545.md) — Asynchronously copies the provided, typed data into a generic data object, returning a progress object.
- [`loadDataRepresentation(for:completionHandler:)`](loaddatarepresentation(for_completionhandler_)~8c2390.md) — Asynchronously copies the universal type data into a generic data object, returning a progress object.
- [`loadFileRepresentation(forTypeIdentifier:completionHandler:)`](loadfilerepresentation(fortypeidentifier_completionhandler_)~4bfe87.md) — Asynchronously writes a copy of the provided, typed data to a temporary file, returning a progress object.
- [`loadFileRepresentation(for:openInPlace:completionHandler:)`](loadfilerepresentation(for_openinplace_completionhandler_)~2b8d24.md) — Asynchronously writes a copy of the universal type data to a temporary file, returning a progress object.
- [`loadObject(ofClass:completionHandler:)`](loadobject(ofclass_completionhandler_)-8ak5d~1f3f46.md) — Asynchronously loads an object of a specified class to an item provider, returning a progress object.
- [`loadObject(ofClass:completionHandler:)`](loadobject(ofclass_completionhandler_)-6pysm~562609.md) — Asynchronously loads an object of a specified class to an item provider, returning a progress object.
- [`loadTransferable(type:completionHandler:)`](loadtransferable(type_completionhandler_)~8d9eca.md) — Asynchronously loads an object of a specified transferable type to an item provider, returning a progress object.
