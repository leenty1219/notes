---
title: "textUnfilteredFileTypes"
path: /documentation/foundation/nsattributedstring/textunfilteredfiletypes
url: https://developer.apple.com/documentation/foundation/nsattributedstring/textunfilteredfiletypes
kind: method
module: Foundation
platforms: "macOS 10.1+ (deprecated 10.5)"
---

# textUnfilteredFileTypes

*Type Method*

Returns an array of strings that represent file types that can be loaded as a text.

**Availability:** macOS 10.1+ (deprecated 10.5)

```occ
+ (NSArray *) textUnfilteredFileTypes;
```

## Return Value

An array of `NSString` objects, consisting of all file types supported by text classes, but does not include those types that can be converted to supported file types through a user-installed filter service.

## Discussion

This list consists of all file types supported by text classes, but does not include those types that can be converted to supported file types through a user-installed filter service. In macOS, the array returned by this method may be passed directly to the `runModalForTypes:` method of [`NSOpenPanel`](../../appkit/nsopenpanel.md).

## See Also

### Deprecated Properties

- [`textFileTypes`](textfiletypes.md) — Returns an array of strings that represent file types that can be loaded as text. *(deprecated)*
- [`textPasteboardTypes`](textpasteboardtypes.md) — Returns an array of pasteboard types that can be loaded as text. *(deprecated)*
- [`textUnfilteredPasteboardTypes`](textunfilteredpasteboardtypes.md) — Returns an array of pasteboard types that can be loaded as text. *(deprecated)*
- [`containsAttachments`](containsattachments.md) — A Boolean value that indicates whether the attribute string contains any attachment attributes. *(deprecated)*
