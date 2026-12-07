---
title: "init(URL:documentAttributes:)"
path: /documentation/foundation/nsattributedstring/init(url:documentattributes:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/init(url:documentattributes:)
kind: init
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.11)"
---

# init(URL:documentAttributes:)

*Initializer*

Initializes a new attributed string object from the data at the specified URL.

**Availability:** macOS 10.0+ (deprecated 10.11)

```swift
init?(URL url: URL, documentAttributes dict: AutoreleasingUnsafeMutablePointer<NSDictionary?>?)
```
*Platforms: macOS*

```swift
init?(url: URL, documentAttributes dict: AutoreleasingUnsafeMutablePointer<NSDictionary?>?)
```
*Platforms: macOS*

## Parameters

- `url`: An `NSURL` object specifying the document to load.
- `dict`: An in-out dictionary containing document-level attributes described in `Document Attributes`. May be `NULL`, in which case no document attributes are returned.

## Return Value

Returns an initialized object, or `nil` if the data can’t be decoded.

## Discussion

The contents of `aURL` are examined to best load the file in whatever format it’s in. Filter services can be used to convert the file into a format recognized by Cocoa. Also returns by reference in `docAttributes` a dictionary containing document-level attributes described in `Document Attributes`. `docAttributes` may be `NULL`, in which case no document attributes are returned. Returns an initialized object, or `nil` if the file at `path` can’t be decoded.

## See Also

### Deprecated Initializers

- [`init(path:documentAttributes:)`](init(path_documentattributes_)~69cc1c.md) — Initializes a new attribute string object from RTF or RTFD data in the file at the specified path. *(deprecated)*
- [`init(fileURL:options:documentAttributes:)`](init(fileurl_options_documentattributes_)~8cc927.md) — Initializes a new attributed string object from the data at the specified URL. *(deprecated)*
