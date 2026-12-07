---
title: "current"
path: /documentation/foundation/urlubiquitousitemdownloadingstatus/current
url: https://developer.apple.com/documentation/foundation/urlubiquitousitemdownloadingstatus/current
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# current

*Type Property*

A local copy of this item exists and is the most up-to-date version known to the device.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let current: URLUbiquitousItemDownloadingStatus
```

## See Also

### Constants

- [`downloaded`](downloaded.md) — A local copy of this item exists, but it is stale. The most recent version will be downloaded as soon as possible.
- [`notDownloaded`](notdownloaded.md) — This item has not been downloaded yet. Use [`startDownloadingUbiquitousItem(at:)`](../filemanager/startdownloadingubiquitousitem(at_)~ef4a95.md) to download it.
