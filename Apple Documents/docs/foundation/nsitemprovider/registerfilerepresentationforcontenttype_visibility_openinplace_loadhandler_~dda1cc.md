---
title: "registerFileRepresentationForContentType:visibility:openInPlace:loadHandler:"
path: /documentation/foundation/nsitemprovider/registerfilerepresentationforcontenttype:visibility:openinplace:loadhandler:
url: https://developer.apple.com/documentation/foundation/nsitemprovider/registerfilerepresentationforcontenttype:visibility:openinplace:loadhandler:
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# registerFileRepresentationForContentType:visibility:openInPlace:loadHandler:

*Instance Method*

Registers a file-backed representation for an item with item visibility, an open-in-place option, and a load handler.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```occ
- (void) registerFileRepresentationForContentType:(UTType *) contentType visibility:(NSItemProviderRepresentationVisibility) visibility openInPlace:(BOOL) openInPlace loadHandler:(NSProgress * (^)(void (^completionHandler)(NSURL *fileURL, BOOL coordinated, NSError *error))) loadHandler;
```

## See Also

### Registering files

- [`registerFileRepresentation(forTypeIdentifier:fileOptions:visibility:loadHandler:)`](registerfilerepresentation(fortypeidentifier_fileoptions_visibility_loadhandler_)~b59f18.md) — Registers a file-backed representation for an item, specifying file options, item visibility, and a load handler.
