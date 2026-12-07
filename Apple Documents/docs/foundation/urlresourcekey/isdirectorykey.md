---
title: "isDirectoryKey"
path: /documentation/foundation/urlresourcekey/isdirectorykey
url: https://developer.apple.com/documentation/foundation/urlresourcekey/isdirectorykey
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isDirectoryKey

*Type Property*

A key for determining whether the resource is a directory.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let isDirectoryKey: URLResourceKey
```

## Discussion

The corresponding value is a read-only Boolean `NSNumber` object.

## See Also

### Directory keys

- [`parentDirectoryURLKey`](parentdirectoryurlkey.md) — The container directory of the resource.
- [`directoryEntryCountKey`](directoryentrycountkey.md) — The key for a count of items in the directory.
