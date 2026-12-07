---
title: "thumbnail"
path: /documentation/foundation/urlresourcevalues/thumbnail
url: https://developer.apple.com/documentation/foundation/urlresourcevalues/thumbnail
kind: property
module: Foundation
platforms: "macOS 10.10+ (deprecated 12.0)"
---

# thumbnail

*Instance Property*

A thumbnail image of the URL.

**Availability:** macOS 10.10+ (deprecated 12.0)

```swift
var thumbnail: NSImage? { get }
```

## Discussion

The URL populates ths property by retrieving the [`thumbnailKey`](../urlresourcekey/thumbnailkey.md) from the resource values, and is `nil` if there’s no value for the key.

## See Also

### Thumbnail values

- [`thumbnailDictionary`](thumbnaildictionary-7jyzz.md) — A dictionary of UIKit image objects keyed by size. *(deprecated)*
- [`thumbnailDictionary`](thumbnaildictionary-4ztst.md) — A dictionary of AppKit image objects keyed by size. *(deprecated)*
