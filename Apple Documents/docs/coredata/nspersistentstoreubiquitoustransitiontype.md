---
title: "NSPersistentStoreUbiquitousTransitionType"
path: /documentation/coredata/nspersistentstoreubiquitoustransitiontype
url: https://developer.apple.com/documentation/coredata/nspersistentstoreubiquitoustransitiontype
kind: enum
module: Core Data
platforms: "iOS 7.0+ (deprecated 10.0), iPadOS 7.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.12), visionOS 1.0+ (deprecated 1.0)"
---

# NSPersistentStoreUbiquitousTransitionType

*Enumeration*

These constants are used as the value corresponding to the [`NSPersistentStoreUbiquitousTransitionTypeKey`](nspersistentstoreubiquitoustransitiontypekey.md) in the user info dictionary of [`NSPersistentStoreCoordinatorStoresWillChangeNotification`](nspersistentstorecoordinatorstoreswillchangenotification.md) and [`NSPersistentStoreCoordinatorStoresDidChangeNotification`](nspersistentstorecoordinatorstoresdidchangenotification.md) notifications to identify the type of event leading to a change.

**Availability:** iOS 7.0+ (deprecated 10.0), iPadOS 7.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.12), visionOS 1.0+ (deprecated 1.0)

```swift
enum NSPersistentStoreUbiquitousTransitionType
```

## Topics

### Constants

- [`NSPersistentStoreUbiquitousTransitionType.accountAdded`](nspersistentstoreubiquitoustransitiontype/accountadded.md) — This value indicates that a new iCloud account is available, and the persistent store in use will or did transition to the new account. *(deprecated)*
- [`NSPersistentStoreUbiquitousTransitionType.accountRemoved`](nspersistentstoreubiquitoustransitiontype/accountremoved.md) — This value indicates that no iCloud account is available, and the persistent store in use will or did transition to the “local” store. *(deprecated)*
- [`NSPersistentStoreUbiquitousTransitionType.contentRemoved`](nspersistentstoreubiquitoustransitiontype/contentremoved.md) — This value indicates that the user has wiped the contents of the iCloud account, usually using Delete All from Documents & Data in Settings. *(deprecated)*
- [`NSPersistentStoreUbiquitousTransitionType.initialImportCompleted`](nspersistentstoreubiquitoustransitiontype/initialimportcompleted.md) — This value indicates that the Core Data integration has finished building a store file that is consistent with the contents of the iCloud account, and is ready to replace the fallback store with that file. *(deprecated)*

### Initializers

- [`init(rawValue:)`](nspersistentstoreubiquitoustransitiontype/init(rawvalue_)~856649.md) *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
