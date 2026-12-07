---
title: "ubiquitousItemSupportedSyncControlsKey"
path: /documentation/foundation/urlresourcekey/ubiquitousitemsupportedsynccontrolskey
url: https://developer.apple.com/documentation/foundation/urlresourcekey/ubiquitousitemsupportedsynccontrolskey
kind: property
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# ubiquitousItemSupportedSyncControlsKey

*Type Property*

The read-only value of the `NSFileManagerSupportedSyncControls` options (value type `NSNumber`).

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static let ubiquitousItemSupportedSyncControlsKey: URLResourceKey
```

## See Also

### Ubiquitous keys

- [`isUbiquitousItemKey`](isubiquitousitemkey.md) — The key for a Boolean value that indicates whether the item is in iCloud storage.
- [`ubiquitousSharedItemMostRecentEditorNameComponentsKey`](ubiquitousshareditemmostrecenteditornamecomponentskey.md) — The key for the name components of the most recent editor.
- [`ubiquitousItemDownloadRequestedKey`](ubiquitousitemdownloadrequestedkey.md) — The key for a Boolean value that indicates whether the system has already made a call [`startDownloadingUbiquitousItem(at:)`](../filemanager/startdownloadingubiquitousitem(at_)~ef4a95.md) to download the item.
- [`ubiquitousItemIsDownloadingKey`](ubiquitousitemisdownloadingkey.md) — The key for a Boolean value that indicates whether the system is downloading the item from iCloud.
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
