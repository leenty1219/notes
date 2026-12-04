---
title: "ubiquitousItemDownloadingStatusKey"
path: /documentation/foundation/urlresourcekey/ubiquitousitemdownloadingstatuskey
url: https://developer.apple.com/documentation/foundation/urlresourcekey/ubiquitousitemdownloadingstatuskey
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# ubiquitousItemDownloadingStatusKey

*Type Property*

The key for the current download state for the item.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let ubiquitousItemDownloadingStatusKey: URLResourceKey
```

## Discussion

The value indicates whether a local copy exists and whether that copy is the most current version of the item. See [`URLUbiquitousItemDownloadingStatus`](../urlubiquitousitemdownloadingstatus.md) for values for this key.

## See Also

### Ubiquitous keys

- [`isUbiquitousItemKey`](isubiquitousitemkey.md) — The key for a Boolean value that indicates whether the item is in iCloud storage.
- [`ubiquitousSharedItemMostRecentEditorNameComponentsKey`](ubiquitousshareditemmostrecenteditornamecomponentskey.md) — The key for the name components of the most recent editor.
- [`ubiquitousItemDownloadRequestedKey`](ubiquitousitemdownloadrequestedkey.md) — The key for a Boolean value that indicates whether the system has already made a call [`startDownloadingUbiquitousItem(at:)`](../filemanager/startdownloadingubiquitousitem(at_)~ef4a95.md) to download the item.
- [`ubiquitousItemIsDownloadingKey`](ubiquitousitemisdownloadingkey.md) — The key for a Boolean value that indicates whether the system is downloading the item from iCloud.
- [`ubiquitousItemDownloadingErrorKey`](ubiquitousitemdownloadingerrorkey.md) — The key for an error object that indicates why downloading the item from iCloud fails.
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
