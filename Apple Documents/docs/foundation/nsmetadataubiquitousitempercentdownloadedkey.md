---
title: "NSMetadataUbiquitousItemPercentDownloadedKey"
path: /documentation/foundation/nsmetadataubiquitousitempercentdownloadedkey
url: https://developer.apple.com/documentation/foundation/nsmetadataubiquitousitempercentdownloadedkey
kind: var
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMetadataUbiquitousItemPercentDownloadedKey

*Global Variable*

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let NSMetadataUbiquitousItemPercentDownloadedKey: String
```

## Discussion

The value is an [`NSNumber`](nsnumber.md) object that contains the percentage of the file that has already been downloaded from the cloud. The value is a double in the range `0.0` to `100.0`.

## See Also

### iCloud Keys

- [`NSMetadataItemIsUbiquitousKey`](nsmetadataitemisubiquitouskey.md)
- [`NSMetadataUbiquitousItemContainerDisplayNameKey`](nsmetadataubiquitousitemcontainerdisplaynamekey.md) — The display name of the container that stores the ubiquitous item.
- [`NSMetadataUbiquitousItemDownloadRequestedKey`](nsmetadataubiquitousitemdownloadrequestedkey.md) — A Boolean value indicating whether a download has been requested for the ubiquitous item.
- [`NSMetadataUbiquitousItemIsExternalDocumentKey`](nsmetadataubiquitousitemisexternaldocumentkey.md) — A Boolean value indicating whether the ubiquitous item is from an external document.
- [`NSMetadataUbiquitousItemURLInLocalContainerKey`](nsmetadataubiquitousitemurlinlocalcontainerkey.md) — The URL for the ubiquitous item in the local container.
- [`NSMetadataUbiquitousItemHasUnresolvedConflictsKey`](nsmetadataubiquitousitemhasunresolvedconflictskey.md)
- [`NSMetadataUbiquitousItemIsDownloadedKey`](nsmetadataubiquitousitemisdownloadedkey.md) *(deprecated)*
- [`NSMetadataUbiquitousItemIsDownloadingKey`](nsmetadataubiquitousitemisdownloadingkey.md)
- [`NSMetadataUbiquitousItemIsUploadedKey`](nsmetadataubiquitousitemisuploadedkey.md)
- [`NSMetadataUbiquitousItemIsUploadingKey`](nsmetadataubiquitousitemisuploadingkey.md)
- [`NSMetadataUbiquitousItemPercentUploadedKey`](nsmetadataubiquitousitempercentuploadedkey.md)
- [`NSMetadataUbiquitousItemDownloadingStatusKey`](nsmetadataubiquitousitemdownloadingstatuskey.md)
- [`NSMetadataUbiquitousItemDownloadingErrorKey`](nsmetadataubiquitousitemdownloadingerrorkey.md)
- [`NSMetadataUbiquitousItemUploadingErrorKey`](nsmetadataubiquitousitemuploadingerrorkey.md)
- [`NSMetadataUbiquitousItemIsSharedKey`](nsmetadataubiquitousitemissharedkey.md) — A Boolean value indicating whether the ubiquitous item is shared.
