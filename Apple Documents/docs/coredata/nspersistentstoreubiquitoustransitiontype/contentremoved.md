---
title: "NSPersistentStoreUbiquitousTransitionType.contentRemoved"
path: /documentation/coredata/nspersistentstoreubiquitoustransitiontype/contentremoved
url: https://developer.apple.com/documentation/coredata/nspersistentstoreubiquitoustransitiontype/contentremoved
kind: case
module: Core Data
platforms: "iOS 7.0+ (deprecated 10.0), iPadOS 7.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.12), visionOS 1.0+ (deprecated 1.0)"
---

# NSPersistentStoreUbiquitousTransitionType.contentRemoved

*Case*

This value indicates that the user has wiped the contents of the iCloud account, usually using Delete All from Documents & Data in Settings.

**Availability:** iOS 7.0+ (deprecated 10.0), iPadOS 7.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.12), visionOS 1.0+ (deprecated 1.0)

```swift
case contentRemoved
```

## Discussion

The Core Data integration will transition to an empty store file as a result of this event.

## See Also

### Constants

- [`NSPersistentStoreUbiquitousTransitionType.accountAdded`](accountadded.md) — This value indicates that a new iCloud account is available, and the persistent store in use will or did transition to the new account. *(deprecated)*
- [`NSPersistentStoreUbiquitousTransitionType.accountRemoved`](accountremoved.md) — This value indicates that no iCloud account is available, and the persistent store in use will or did transition to the “local” store. *(deprecated)*
- [`NSPersistentStoreUbiquitousTransitionType.initialImportCompleted`](initialimportcompleted.md) — This value indicates that the Core Data integration has finished building a store file that is consistent with the contents of the iCloud account, and is ready to replace the fallback store with that file. *(deprecated)*
