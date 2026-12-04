---
title: "textFileTypes"
path: /documentation/foundation/nsattributedstring/textfiletypes
url: https://developer.apple.com/documentation/foundation/nsattributedstring/textfiletypes
kind: method
module: Foundation
platforms: "macOS 10.1+ (deprecated 10.5)"
---

# textFileTypes

*Type Method*

Returns an array of strings that represent file types that can be loaded as text.

**Availability:** macOS 10.1+ (deprecated 10.5)

```occ
+ (NSArray *) textFileTypes;
```

## Return Value

An array of `NSString` objects, containing file extensions and HFS file types. By default, the list returned by this method includes “`txt`”, “`rtf`”, “`rtfd`”, and “`html`”.

## Discussion

This list includes all file types supported by text classes, plus those types that can be converted to supported file types through a user-installed filter service. The array returned by this method may be passed directly to the `runModalForTypes:` method of [`NSOpenPanel`](../../appkit/nsopenpanel.md).

When creating a subclass of `NSAttributedString` that accepts text data from non-default file types, override [`textUnfilteredTypes`](textunfilteredtypes.md) to notify `NSAttributedString` of the file types your class supports.

## See Also

### Deprecated Properties

- [`textUnfilteredFileTypes`](textunfilteredfiletypes.md) — Returns an array of strings that represent file types that can be loaded as a text. *(deprecated)*
- [`textPasteboardTypes`](textpasteboardtypes.md) — Returns an array of pasteboard types that can be loaded as text. *(deprecated)*
- [`textUnfilteredPasteboardTypes`](textunfilteredpasteboardtypes.md) — Returns an array of pasteboard types that can be loaded as text. *(deprecated)*
- [`containsAttachments`](containsattachments.md) — A Boolean value that indicates whether the attribute string contains any attachment attributes. *(deprecated)*
