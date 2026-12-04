---
title: "NSMetadataUbiquitousItemIsDownloadedKey"
path: /documentation/foundation/nsmetadataubiquitousitemisdownloadedkey
url: https://developer.apple.com/documentation/foundation/nsmetadataubiquitousitemisdownloadedkey
kind: var
module: Foundation
platforms: "iOS 5.0+ (deprecated 7.0), iPadOS 5.0+ (deprecated 7.0), Mac Catalyst 5.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# NSMetadataUbiquitousItemIsDownloadedKey

*Global Variable*

**Availability:** iOS 5.0+ (deprecated 7.0), iPadOS 5.0+ (deprecated 7.0), Mac Catalyst 5.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
let NSMetadataUbiquitousItemIsDownloadedKey: String
```

## Discussion

The value is an [`NSNumber`](nsnumber.md) object that contains a Boolean indicating whether the current version of the item has been downloaded and is available locally.

This constant is deprecated in iOS 7 and OS X v10.9; use [`NSMetadataUbiquitousItemDownloadingStatusKey`](nsmetadataubiquitousitemdownloadingstatuskey.md) instead.

## See Also

### iCloud Keys

- [`NSMetadataItemIsUbiquitousKey`](nsmetadataitemisubiquitouskey.md)
- [`NSMetadataUbiquitousItemContainerDisplayNameKey`](nsmetadataubiquitousitemcontainerdisplaynamekey.md) — The display name of the container that stores the ubiquitous item.
- [`NSMetadataUbiquitousItemDownloadRequestedKey`](nsmetadataubiquitousitemdownloadrequestedkey.md) — A Boolean value indicating whether a download has been requested for the ubiquitous item.
- [`NSMetadataUbiquitousItemIsExternalDocumentKey`](nsmetadataubiquitousitemisexternaldocumentkey.md) — A Boolean value indicating whether the ubiquitous item is from an external document.
- [`NSMetadataUbiquitousItemURLInLocalContainerKey`](nsmetadataubiquitousitemurlinlocalcontainerkey.md) — The URL for the ubiquitous item in the local container.
- [`NSMetadataUbiquitousItemHasUnresolvedConflictsKey`](nsmetadataubiquitousitemhasunresolvedconflictskey.md)
- [`NSMetadataUbiquitousItemIsDownloadingKey`](nsmetadataubiquitousitemisdownloadingkey.md)
- [`NSMetadataUbiquitousItemIsUploadedKey`](nsmetadataubiquitousitemisuploadedkey.md)
- [`NSMetadataUbiquitousItemIsUploadingKey`](nsmetadataubiquitousitemisuploadingkey.md)
- [`NSMetadataUbiquitousItemPercentDownloadedKey`](nsmetadataubiquitousitempercentdownloadedkey.md)
- [`NSMetadataUbiquitousItemPercentUploadedKey`](nsmetadataubiquitousitempercentuploadedkey.md)
- [`NSMetadataUbiquitousItemDownloadingStatusKey`](nsmetadataubiquitousitemdownloadingstatuskey.md)
- [`NSMetadataUbiquitousItemDownloadingErrorKey`](nsmetadataubiquitousitemdownloadingerrorkey.md)
- [`NSMetadataUbiquitousItemUploadingErrorKey`](nsmetadataubiquitousitemuploadingerrorkey.md)
- [`NSMetadataUbiquitousItemIsSharedKey`](nsmetadataubiquitousitemissharedkey.md) — A Boolean value indicating whether the ubiquitous item is shared.
