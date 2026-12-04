---
title: "parentDirectoryURLKey"
path: /documentation/foundation/urlresourcekey/parentdirectoryurlkey
url: https://developer.apple.com/documentation/foundation/urlresourcekey/parentdirectoryurlkey
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# parentDirectoryURLKey

*Type Property*

The container directory of the resource.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let parentDirectoryURLKey: URLResourceKey
```

## Discussion

The corresponding value is a read-only `NSURL` object, or `nil` if the resource is the root directory of its volume.

## See Also

### Directory keys

- [`isDirectoryKey`](isdirectorykey.md) — A key for determining whether the resource is a directory.
- [`directoryEntryCountKey`](directoryentrycountkey.md) — The key for a count of items in the directory.
