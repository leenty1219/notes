---
title: "loadDataRepresentationForContentType:completionHandler:"
path: /documentation/foundation/nsitemprovider/loaddatarepresentationforcontenttype:completionhandler:
url: https://developer.apple.com/documentation/foundation/nsitemprovider/loaddatarepresentationforcontenttype:completionhandler:
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# loadDataRepresentationForContentType:completionHandler:

*Instance Method*

Asynchronously copies the provided, typed data into a generic data object, returning a progress object.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```occ
- (NSProgress *) loadDataRepresentationForContentType:(UTType *) contentType completionHandler:(void (^)(NSData *data, NSError *error)) completionHandler;
```

## See Also

### Loading the provider’s contents

- [`loadItem(forTypeIdentifier:options:completionHandler:)`](loaditem(fortypeidentifier_options_completionhandler_)~41517a.md) — Loads the item’s data and coerces it to the specified type. *(deprecated)*
- [`loadDataRepresentation(forTypeIdentifier:completionHandler:)`](loaddatarepresentation(fortypeidentifier_completionhandler_)~906545.md) — Asynchronously copies the provided, typed data into a generic data object, returning a progress object.
- [`loadFileRepresentation(forTypeIdentifier:completionHandler:)`](loadfilerepresentation(fortypeidentifier_completionhandler_)~4bfe87.md) — Asynchronously writes a copy of the provided, typed data to a temporary file, returning a progress object.
- [`loadFileRepresentationForContentType:openInPlace:completionHandler:`](loadfilerepresentationforcontenttype_openinplace_completionhandler_~bf421e.md) — Asynchronously copies the content type data into a generic data object with the specified parameters.
- [`loadInPlaceFileRepresentation(forTypeIdentifier:completionHandler:)`](loadinplacefilerepresentation(fortypeidentifier_completionhandler_)~e04b9d.md) — Asynchronously opens a file in place, if possible, returning a progress object.
- [`loadObject(ofClass:completionHandler:)`](loadobject(ofclass_completionhandler_)-8ak5d~1f3f46.md) — Asynchronously loads an object of a specified class to an item provider, returning a progress object.
