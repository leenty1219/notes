---
title: "registerDataRepresentationForContentType:visibility:loadHandler:"
path: /documentation/foundation/nsitemprovider/registerdatarepresentationforcontenttype:visibility:loadhandler:
url: https://developer.apple.com/documentation/foundation/nsitemprovider/registerdatarepresentationforcontenttype:visibility:loadhandler:
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# registerDataRepresentationForContentType:visibility:loadHandler:

*Instance Method*

Lazily registers an item, according to the item provider type coercion policy.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```occ
- (void) registerDataRepresentationForContentType:(UTType *) contentType visibility:(NSItemProviderRepresentationVisibility) visibility loadHandler:(NSProgress * (^)(void (^completionHandler)(NSData *data, NSError *error))) loadHandler;
```

## Parameters

- `contentType`: A string that represents the desired UTI.
- `visibility`: The [`NSItemProviderRepresentationVisibility`](../nsitemproviderrepresentationvisibility.md) setting.
- `loadHandler`: A block capable of returning the data item as the specified type. For information about implementing this block, see [`NSItemProvider.LoadHandler`](loadhandler.md).

## See Also

### Registering data

- [`registerDataRepresentation(forTypeIdentifier:visibility:loadHandler:)`](registerdatarepresentation(fortypeidentifier_visibility_loadhandler_)~44bb0b.md) — Registers a data-backed representation for an item, specifiying item visibility and a load handler.
- [`registerItem(forTypeIdentifier:loadHandler:)`](registeritem(fortypeidentifier_loadhandler_)~337965.md) — Lazily registers an item, according to the item provider type coercion policy. *(deprecated)*
