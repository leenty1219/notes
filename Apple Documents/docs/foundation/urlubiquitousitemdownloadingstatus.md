---
title: "URLUbiquitousItemDownloadingStatus"
path: /documentation/foundation/urlubiquitousitemdownloadingstatus
url: https://developer.apple.com/documentation/foundation/urlubiquitousitemdownloadingstatus
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLUbiquitousItemDownloadingStatus

*Structure*

Values that describe the iCloud storage state of a file.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct URLUbiquitousItemDownloadingStatus
```

## Discussion

These constants are possible values for the [`ubiquitousItemDownloadingStatusKey`](urlresourcekey/ubiquitousitemdownloadingstatuskey.md) key.

## Topics

### Creating a Download Status Instance

- [`init(rawValue:)`](urlubiquitousitemdownloadingstatus/init(rawvalue_)~856649.md) — Creates a download status instance from the provided constant string.

### Constants

- [`current`](urlubiquitousitemdownloadingstatus/current.md) — A local copy of this item exists and is the most up-to-date version known to the device.
- [`downloaded`](urlubiquitousitemdownloadingstatus/downloaded.md) — A local copy of this item exists, but it is stale. The most recent version will be downloaded as soon as possible.
- [`notDownloaded`](urlubiquitousitemdownloadingstatus/notdownloaded.md) — This item has not been downloaded yet. Use [`startDownloadingUbiquitousItem(at:)`](filemanager/startdownloadingubiquitousitem(at_)~ef4a95.md) to download it.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Ubiquitous keys

- [`isUbiquitousItemKey`](urlresourcekey/isubiquitousitemkey.md) — The key for a Boolean value that indicates whether the item is in iCloud storage.
- [`ubiquitousSharedItemMostRecentEditorNameComponentsKey`](urlresourcekey/ubiquitousshareditemmostrecenteditornamecomponentskey.md) — The key for the name components of the most recent editor.
- [`ubiquitousItemDownloadRequestedKey`](urlresourcekey/ubiquitousitemdownloadrequestedkey.md) — The key for a Boolean value that indicates whether the system has already made a call [`startDownloadingUbiquitousItem(at:)`](filemanager/startdownloadingubiquitousitem(at_)~ef4a95.md) to download the item.
- [`ubiquitousItemIsDownloadingKey`](urlresourcekey/ubiquitousitemisdownloadingkey.md) — The key for a Boolean value that indicates whether the system is downloading the item from iCloud.
- [`ubiquitousItemDownloadingErrorKey`](urlresourcekey/ubiquitousitemdownloadingerrorkey.md) — The key for an error object that indicates why downloading the item from iCloud fails.
- [`ubiquitousItemDownloadingStatusKey`](urlresourcekey/ubiquitousitemdownloadingstatuskey.md) — The key for the current download state for the item.
- [`ubiquitousItemIsExcludedFromSyncKey`](urlresourcekey/ubiquitousitemisexcludedfromsynckey.md) — The key of a Boolean value that indicates whether the system excludes the item from syncing.
- [`ubiquitousItemIsUploadedKey`](urlresourcekey/ubiquitousitemisuploadedkey.md) — The key for a Boolean value that indicates whether the system uploads the item’s data to iCloud storage.
- [`ubiquitousItemIsUploadingKey`](urlresourcekey/ubiquitousitemisuploadingkey.md) — The key for a Boolean value that indicates whether the system is uploading the item to iCloud.
- [`ubiquitousItemUploadingErrorKey`](urlresourcekey/ubiquitousitemuploadingerrorkey.md) — The key for an error object that indicates why uploading the item to iCloud fails.
- [`ubiquitousItemHasUnresolvedConflictsKey`](urlresourcekey/ubiquitousitemhasunresolvedconflictskey.md) — The key for a Boolean value that indicates whether this item has outstanding conflicts.
- [`ubiquitousItemContainerDisplayNameKey`](urlresourcekey/ubiquitousitemcontainerdisplaynamekey.md) — The key for a string that contains the name of the item’s container as it appears to the user.
- [`ubiquitousSharedItemOwnerNameComponentsKey`](urlresourcekey/ubiquitousshareditemownernamecomponentskey.md) — The key for the name components of the item’s owner.
- [`ubiquitousSharedItemCurrentUserPermissionsKey`](urlresourcekey/ubiquitousshareditemcurrentuserpermissionskey.md) — The key for the current user’s permissions.
- [`ubiquitousSharedItemCurrentUserRoleKey`](urlresourcekey/ubiquitousshareditemcurrentuserrolekey.md) — The key for the role of the current user.
