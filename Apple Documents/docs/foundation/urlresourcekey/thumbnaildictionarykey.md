---
title: "thumbnailDictionaryKey"
path: /documentation/foundation/urlresourcekey/thumbnaildictionarykey
url: https://developer.apple.com/documentation/foundation/urlresourcekey/thumbnaildictionarykey
kind: property
module: Foundation
platforms: "iOS 8.0+ (deprecated 15.0), iPadOS 8.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.10+ (deprecated 12.0), tvOS 9.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 8.0)"
---

# thumbnailDictionaryKey

*Type Property*

A dictionary of NSImage/UIImage objects keyed by size (read-write). See [`URLThumbnailDictionaryItem`](../urlthumbnaildictionaryitem.md) for a list of possible keys.

**Availability:** iOS 8.0+ (deprecated 15.0), iPadOS 8.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.10+ (deprecated 12.0), tvOS 9.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 8.0)

```swift
static let thumbnailDictionaryKey: URLResourceKey
```

## See Also

### Thumbnail keys

- [`thumbnailKey`](thumbnailkey.md) — All thumbnails as a single NSImage (read-write). *(deprecated)*
- [`URLThumbnailDictionaryItem`](../urlthumbnaildictionaryitem.md) — Possible keys for the [`thumbnailDictionaryKey`](thumbnaildictionarykey.md) dictionary.
