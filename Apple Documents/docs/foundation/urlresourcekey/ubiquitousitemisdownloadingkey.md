---
title: "ubiquitousItemIsDownloadingKey"
path: /documentation/foundation/urlresourcekey/ubiquitousitemisdownloadingkey
url: https://developer.apple.com/documentation/foundation/urlresourcekey/ubiquitousitemisdownloadingkey
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# ubiquitousItemIsDownloadingKey

*Type Property*

The key for a Boolean value that indicates whether the system is downloading the item from iCloud.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let ubiquitousItemIsDownloadingKey: URLResourceKey
```

## Discussion

The system returns the read-only value as a Boolean [`NSNumber`](../nsnumber.md). The value is `true` if the system is downloading this item from iCloud; otherwise, `false`.

## See Also

### Ubiquitous keys

- [`isUbiquitousItemKey`](isubiquitousitemkey.md) — The key for a Boolean value that indicates whether the item is in iCloud storage.
- [`ubiquitousSharedItemMostRecentEditorNameComponentsKey`](ubiquitousshareditemmostrecenteditornamecomponentskey.md) — The key for the name components of the most recent editor.
- [`ubiquitousItemDownloadRequestedKey`](ubiquitousitemdownloadrequestedkey.md) — The key for a Boolean value that indicates whether the system has already made a call [`startDownloadingUbiquitousItem(at:)`](../filemanager/startdownloadingubiquitousitem(at_)~ef4a95.md) to download the item.
- [`ubiquitousItemDownloadingErrorKey`](ubiquitousitemdownloadingerrorkey.md) — The key for an error object that indicates why downloading the item from iCloud fails.
- [`ubiquitousItemDownloadingStatusKey`](ubiquitousitemdownloadingstatuskey.md) — The key for the current download state for the item.
- [`URLUbiquitousItemDownloadingStatus`](../urlubiquitousitemdownloadingstatus.md) — Values that describe the iCloud storage state of a file.
- [`ubiquitousItemIsExcludedFromSyncKey`](ubiquitousitemisexcludedfromsynckey.md) — The key of a Boolean value that indicates whether the system excludes the item from syncing.
- [`ubiquitousItemIsUploadedKey`](ubiquitousitemisuploadedkey.md) — The key for a Boolean value that indicates whether the system uploads the item’s data to iCloud storage.
- [`ubiquitousItemIsUploadingKey`](ubiquitousitemisuploadingkey.md) — The key for a Boolean value that indicates whether the system is uploading the item to iCloud.
- [`ubiquitousItemUploadingErrorKey`](ubiquitousitemuploadingerrorkey.md) — The key for an error object that indicates why uploading the item to iCloud fails.
- [`ubiquitousItemHasUnresolvedConflictsKey`](ubiquitousitemhasunresolvedconflictskey.md) — The key for a Boolean value that indicates whether this item has outstanding conflicts.
- [`ubiquitousItemContainerDisplayNameKey`](ubiquitousitemcontainerdisplaynamekey.md) — The key for a string that contains the name of the item’s container as it appears to the user.
- [`ubiquitousSharedItemOwnerNameComponentsKey`](ubiquitousshareditemownernamecomponentskey.md) — The key for the name components of the item’s owner.
- [`ubiquitousSharedItemCurrentUserPermissionsKey`](ubiquitousshareditemcurrentuserpermissionskey.md) — The key for the current user’s permissions.
- [`ubiquitousSharedItemCurrentUserRoleKey`](ubiquitousshareditemcurrentuserrolekey.md) — The key for the role of the current user.
