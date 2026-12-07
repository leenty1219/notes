---
title: "read(from:options:documentAttributes:)"
path: /documentation/foundation/nsmutableattributedstring/read(from:options:documentattributes:)-85y1d
url: https://developer.apple.com/documentation/foundation/nsmutableattributedstring/read(from:options:documentattributes:)-85y1d
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.11)"
---

# read(from:options:documentAttributes:)

*Instance Method*

Sets the contents of receiver from the file at the specified URL.

**Availability:** macOS 10.0+ (deprecated 10.11)

```swift
func read(from url: URL, options: [AnyHashable : Any] = [:], documentAttributes dict: AutoreleasingUnsafeMutablePointer<NSDictionary?>?) -> Bool
```

## Parameters

- `url`: The URL of the document to open.
- `options`: The option keys for importing the document. For a list of possible values, see “Option keys for importing documents” in [`NSAttributedString`](../nsattributedstring.md).
- `dict`: On return, contains the document attributes. For a list of possible values, see “Document Attributes” in [`NSAttributedString`](../nsattributedstring.md).

## Return Value

[`true`](../../swift/true.md) if the attributed string is created successfully or [`false`](../../swift/false.md) if it was not.

## Discussion

Filter services can be used to convert the contents of the URL into a format recognized by Cocoa.

## See Also

### Deprecated

- [`read(from:options:documentAttributes:)`](read(from_options_documentattributes_)-967j7~a1e216.md) — Sets the contents of the receiver from the specified data object`.` *(deprecated)*
- [`read(fromFileURL:options:documentAttributes:)`](read(fromfileurl_options_documentattributes_)~1b93dc.md) — Sets the contents of the receiver from the file at the given URL. *(deprecated)*
