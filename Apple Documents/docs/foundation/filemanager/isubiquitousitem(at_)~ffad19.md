---
title: "isUbiquitousItem(at:)"
path: /documentation/foundation/filemanager/isubiquitousitem(at:)
url: https://developer.apple.com/documentation/foundation/filemanager/isubiquitousitem(at:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isUbiquitousItem(at:)

*Instance Method*

Returns a Boolean indicating whether the item is targeted for storage in iCloud.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isUbiquitousItem(at url: URL) -> Bool
```

## Parameters

- `url`: Specify the URL for the file or directory whose status you want to check.

## Return Value

[`true`](../../swift/true.md) if the item is targeted for iCloud storage or [`false`](../../swift/false.md) if it is not. This method also returns [`false`](../../swift/false.md) if no item exists at `url`.

## Discussion

This method reflects only whether the item should be stored in iCloud because a call was made to the  [`setUbiquitous(_:itemAt:destinationURL:)`](setubiquitous(__itemat_destinationurl_)~7bd104.md) method with a value of [`true`](../../swift/true.md) for its `flag` parameter. This method does not reflect whether the file has actually been uploaded to any iCloud servers. To determine a file’s upload status, check the `NSURLUbiquitousItemIsUploadedKey` attribute of the corresponding [`NSURL`](../nsurl.md) object.

## See Also

### Managing iCloud-based items

- [`ubiquityIdentityToken`](ubiquityidentitytoken.md) — An opaque token that represents the current user’s iCloud Drive Documents identity.
- [`url(forUbiquityContainerIdentifier:)`](url(forubiquitycontaineridentifier_)~ff67bf.md) — Returns the URL for the iCloud container associated with the specified identifier and establishes access to that container.
- [`setUbiquitous(_:itemAt:destinationURL:)`](setubiquitous(__itemat_destinationurl_)~7bd104.md) — Indicates whether the item at the specified URL should be stored in iCloud.
- [`startDownloadingUbiquitousItem(at:)`](startdownloadingubiquitousitem(at_)~ef4a95.md) — Starts downloading (if necessary) the specified item to the local system.
- [`evictUbiquitousItem(at:)`](evictubiquitousitem(at_)~5e2339.md) — Removes the local copy of the specified item that’s stored in iCloud.
- [`url(forPublishingUbiquitousItemAt:expiration:)`](url(forpublishingubiquitousitemat_expiration_)~0a9e45.md) — Returns a URL that can be emailed to users to allow them to download a copy of a flat file item from iCloud.
