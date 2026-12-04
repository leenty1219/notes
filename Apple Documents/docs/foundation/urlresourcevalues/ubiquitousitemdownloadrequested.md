---
title: "ubiquitousItemDownloadRequested"
path: /documentation/foundation/urlresourcevalues/ubiquitousitemdownloadrequested
url: https://developer.apple.com/documentation/foundation/urlresourcevalues/ubiquitousitemdownloadrequested
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# ubiquitousItemDownloadRequested

*Instance Property*

A Boolean value that indicates whether the user or the system requests a download of the item.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var ubiquitousItemDownloadRequested: Bool? { get }
```

## Discussion

You can request the download of a shared item with [`startDownloadingUbiquitousItem(at:)`](../filemanager/startdownloadingubiquitousitem(at_)~ef4a95.md).

## See Also

### Ubiquitous values

- [`isUbiquitousItem`](isubiquitousitem.md) — A Boolean value that indicates whether the item is in the iCloud storage.
- [`ubiquitousItemIsShared`](ubiquitousitemisshared.md) — A Boolean value that indicates a shared item.
- [`ubiquitousItemIsExcludedFromSync`](ubiquitousitemisexcludedfromsync.md) — A Boolean value that indicates the system excludes the item from syncing.
- [`ubiquitousSharedItemCurrentUserPermissions`](ubiquitousshareditemcurrentuserpermissions.md) — The current user’s permissions for the shared item.
- [`ubiquitousSharedItemCurrentUserRole`](ubiquitousshareditemcurrentuserrole.md) — The current user’s role for the shared item.
- [`ubiquitousSharedItemMostRecentEditorNameComponents`](ubiquitousshareditemmostrecenteditornamecomponents.md) — The name components of the most recent editor of the shared item.
- [`ubiquitousSharedItemOwnerNameComponents`](ubiquitousshareditemownernamecomponents.md) — The name components of the owner of the shared item.
- [`ubiquitousItemContainerDisplayName`](ubiquitousitemcontainerdisplayname.md) — The name of the item’s container as the system displays it to users.
- [`ubiquitousItemDownloadingError`](ubiquitousitemdownloadingerror.md) — The error when downloading the item from iCloud fails.
- [`ubiquitousItemDownloadingStatus`](ubiquitousitemdownloadingstatus.md) — The download status of the item.
- [`ubiquitousItemHasUnresolvedConflicts`](ubiquitousitemhasunresolvedconflicts.md) — A Boolean value that indicates whether the item has outstanding conflicts.
- [`ubiquitousItemIsDownloading`](ubiquitousitemisdownloading.md) — A Boolean value that indicates whether the system is downloading the item.
- [`ubiquitousItemIsUploaded`](ubiquitousitemisuploaded.md) — A Boolean value that indicates whether data is present in the cloud for the item.
- [`ubiquitousItemIsUploading`](ubiquitousitemisuploading.md) — A Boolean value that indicates whether the system is uploading the item.
- [`ubiquitousItemUploadingError`](ubiquitousitemuploadingerror.md) — The error when uploading the item to iCloud fails.
