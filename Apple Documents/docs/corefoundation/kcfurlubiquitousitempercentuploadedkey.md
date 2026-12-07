---
title: "kCFURLUbiquitousItemPercentUploadedKey"
path: /documentation/corefoundation/kcfurlubiquitousitempercentuploadedkey
url: https://developer.apple.com/documentation/corefoundation/kcfurlubiquitousitempercentuploadedkey
kind: var
module: Core Foundation
platforms: "iOS 5.0+ (deprecated 6.0), iPadOS 5.0+ (deprecated 6.0), Mac Catalyst 5.0+ (deprecated 6.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# kCFURLUbiquitousItemPercentUploadedKey

*Global Variable*

**Availability:** iOS 5.0+ (deprecated 6.0), iPadOS 5.0+ (deprecated 6.0), Mac Catalyst 5.0+ (deprecated 6.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
let kCFURLUbiquitousItemPercentUploadedKey: CFString!
```

## Discussion

A `CFNumber` value that provides the status of the upload in progress.

Deprecated. Use [`NSMetadataQuery`](../foundation/nsmetadataquery.md) and [`NSMetadataUbiquitousItemPercentUploadedKey`](../foundation/nsmetadataubiquitousitempercentuploadedkey.md) on [`NSMetadataItem`](../foundation/nsmetadataitem.md) instead.

## See Also

### Constants

- [`kCFURLIsUbiquitousItemKey`](kcfurlisubiquitousitemkey.md) — A `CFBoolean` value that tells whether the item is synced to the cloud. (read-only)
- [`kCFURLUbiquitousItemHasUnresolvedConflictsKey`](kcfurlubiquitousitemhasunresolvedconflictskey.md) — A `CFBoolean` value that tells whether the item has conflicts outstanding. (read-only)
- [`kCFURLUbiquitousItemIsDownloadedKey`](kcfurlubiquitousitemisdownloadedkey.md) — A `CFBoolean` value that tells whether there is local data present for the item. (read-only) *(deprecated)*
- [`kCFURLUbiquitousItemIsDownloadingKey`](kcfurlubiquitousitemisdownloadingkey.md) — A `CFBoolean` value that tells whether data for the item is being downloaded. (read-only)
- [`kCFURLUbiquitousItemIsUploadedKey`](kcfurlubiquitousitemisuploadedkey.md) — A `CFBoolean` value that tells whether there is data present in the cloud for this item. (read-only)
- [`kCFURLUbiquitousItemIsUploadingKey`](kcfurlubiquitousitemisuploadingkey.md) — A `CFBoolean` value that tells whether data for the item is being uploaded. (read-only)
- [`kCFURLUbiquitousItemPercentDownloadedKey`](kcfurlubiquitousitempercentdownloadedkey.md) *(deprecated)*
