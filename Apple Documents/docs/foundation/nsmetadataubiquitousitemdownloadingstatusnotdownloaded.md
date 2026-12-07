---
title: "NSMetadataUbiquitousItemDownloadingStatusNotDownloaded"
path: /documentation/foundation/nsmetadataubiquitousitemdownloadingstatusnotdownloaded
url: https://developer.apple.com/documentation/foundation/nsmetadataubiquitousitemdownloadingstatusnotdownloaded
kind: var
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMetadataUbiquitousItemDownloadingStatusNotDownloaded

*Global Variable*

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let NSMetadataUbiquitousItemDownloadingStatusNotDownloaded: String
```

## Discussion

A string used as the value for [`NSMetadataUbiquitousItemPercentUploadedKey`](nsmetadataubiquitousitempercentuploadedkey.md) to indicate that this item has not been downloaded yet.

You can use [`startDownloadingUbiquitousItem(at:)`](filemanager/startdownloadingubiquitousitem(at_)~ef4a95.md) to download the item.

## See Also

### iCloud Download Status Values

- [`NSMetadataUbiquitousItemDownloadingStatusCurrent`](nsmetadataubiquitousitemdownloadingstatuscurrent.md)
- [`NSMetadataUbiquitousItemDownloadingStatusDownloaded`](nsmetadataubiquitousitemdownloadingstatusdownloaded.md)
