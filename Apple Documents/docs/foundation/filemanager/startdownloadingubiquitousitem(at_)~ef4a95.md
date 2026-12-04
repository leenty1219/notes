---
title: "startDownloadingUbiquitousItem(at:)"
path: /documentation/foundation/filemanager/startdownloadingubiquitousitem(at:)
url: https://developer.apple.com/documentation/foundation/filemanager/startdownloadingubiquitousitem(at:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# startDownloadingUbiquitousItem(at:)

*Instance Method*

Starts downloading (if necessary) the specified item to the local system.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func startDownloadingUbiquitousItem(at url: URL) throws
```

## Parameters

- `url`: The URL for the file or directory in the cloud that you want to download.

## Discussion

If a cloud-based file or directory has not been downloaded yet, calling this method starts the download process. If the item exists locally, calling this method synchronizes the local copy with the version in the cloud.

For a given URL, you can determine if a file is downloaded by getting the value of the [`NSMetadataUbiquitousItemDownloadingStatusKey`](../nsmetadataubiquitousitemdownloadingstatuskey.md) key. You can also use related keys to determine the current progress in downloading the file.

> **Handling Errors in Swift**
>
>  In Swift, this method returns `Void` and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Managing iCloud-based items

- [`ubiquityIdentityToken`](ubiquityidentitytoken.md) — An opaque token that represents the current user’s iCloud Drive Documents identity.
- [`url(forUbiquityContainerIdentifier:)`](url(forubiquitycontaineridentifier_)~ff67bf.md) — Returns the URL for the iCloud container associated with the specified identifier and establishes access to that container.
- [`isUbiquitousItem(at:)`](isubiquitousitem(at_)~ffad19.md) — Returns a Boolean indicating whether the item is targeted for storage in iCloud.
- [`setUbiquitous(_:itemAt:destinationURL:)`](setubiquitous(__itemat_destinationurl_)~7bd104.md) — Indicates whether the item at the specified URL should be stored in iCloud.
- [`evictUbiquitousItem(at:)`](evictubiquitousitem(at_)~5e2339.md) — Removes the local copy of the specified item that’s stored in iCloud.
- [`url(forPublishingUbiquitousItemAt:expiration:)`](url(forpublishingubiquitousitemat_expiration_)~0a9e45.md) — Returns a URL that can be emailed to users to allow them to download a copy of a flat file item from iCloud.
