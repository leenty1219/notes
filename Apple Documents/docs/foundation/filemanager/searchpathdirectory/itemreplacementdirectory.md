---
title: "FileManager.SearchPathDirectory.itemReplacementDirectory"
path: /documentation/foundation/filemanager/searchpathdirectory/itemreplacementdirectory
url: https://developer.apple.com/documentation/foundation/filemanager/searchpathdirectory/itemreplacementdirectory
kind: case
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# FileManager.SearchPathDirectory.itemReplacementDirectory

*Case*

The constant used to create a temporary directory.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case itemReplacementDirectory
```

## Discussion

Pass this constant to the [`FileManager`](../../filemanager.md) method [`url(for:in:appropriateFor:create:)`](../url(for_in_appropriatefor_create_)~976d40.md) in order to create a temporary directory.

## See Also

### Directory Locations

- [`FileManager.SearchPathDirectory.applicationDirectory`](applicationdirectory.md) — Supported applications (`/Applications`).
- [`FileManager.SearchPathDirectory.demoApplicationDirectory`](demoapplicationdirectory.md) — Unsupported applications and demonstration versions.
- [`FileManager.SearchPathDirectory.developerApplicationDirectory`](developerapplicationdirectory.md) — Developer applications (`/Developer/Applications`).
- [`FileManager.SearchPathDirectory.adminApplicationDirectory`](adminapplicationdirectory.md) — System and network administration applications.
- [`FileManager.SearchPathDirectory.libraryDirectory`](librarydirectory.md) — Various user-visible documentation, support, and configuration files (`/Library`).
- [`FileManager.SearchPathDirectory.developerDirectory`](developerdirectory.md) — Developer resources (`/Developer`).
- [`FileManager.SearchPathDirectory.userDirectory`](userdirectory.md) — User home directories (`/Users`).
- [`FileManager.SearchPathDirectory.documentationDirectory`](documentationdirectory.md) — Documentation.
- [`FileManager.SearchPathDirectory.documentDirectory`](documentdirectory.md) — Document directory.
- [`FileManager.SearchPathDirectory.coreServiceDirectory`](coreservicedirectory.md) — Core services (`System/Library/CoreServices`).
- [`FileManager.SearchPathDirectory.autosavedInformationDirectory`](autosavedinformationdirectory.md) — The user’s autosaved documents (`Library/Autosave Information`).
- [`FileManager.SearchPathDirectory.desktopDirectory`](desktopdirectory.md) — The user’s desktop directory.
- [`FileManager.SearchPathDirectory.cachesDirectory`](cachesdirectory.md) — Discardable cache files (`Library/Caches`).
- [`FileManager.SearchPathDirectory.applicationSupportDirectory`](applicationsupportdirectory.md) — Application support files (`Library/Application Support`).
- [`FileManager.SearchPathDirectory.downloadsDirectory`](downloadsdirectory.md) — The user’s downloads directory.
