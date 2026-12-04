---
title: "characterEncoding"
path: /documentation/foundation/nsattributedstring/documentreadingoptionkey/characterencoding
url: https://developer.apple.com/documentation/foundation/nsattributedstring/documentreadingoptionkey/characterencoding
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# characterEncoding

*Type Property*

The string encoding.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let characterEncoding: NSAttributedString.DocumentReadingOptionKey
```

## Discussion

For plain text documents; [`NSNumber`](../../nsnumber.md) containing the unsigned int [`NSStringEncoding`](../../nsstringencoding.md) to override any encoding specified in an HTML document. The previous string constant was `@"CharacterEncoding"`.

## See Also

### Getting the document options

- [`baseURL`](baseurl.md) — The base URL for HTML documents.
- [`defaultAttributes`](defaultattributes.md) — The default attributes to apply to plain files.
- [`documentType`](documenttype.md) — The document type.
- [`fileType`](filetype.md) — The file type.
- [`readAccessURL`](readaccessurl.md) — The local files WebKit can access when loading content.
- [`textEncodingName`](textencodingname.md) — The text encoding to use.
- [`textSizeMultiplier`](textsizemultiplier.md) — The scale factor for font sizes.
- [`timeout`](timeout.md) — The time, in seconds, to wait for a document to finish loading.
- [`webPreferences`](webpreferences.md) — A WebPreferences object.
- [`webResourceLoadDelegate`](webresourceloaddelegate.md) — An object to serve as the web resource loading delegate.
