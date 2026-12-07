---
title: "lock()"
path: /documentation/coredata/nspersistentstorecoordinator/lock()
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/lock()
kind: method
module: Core Data
platforms: "iOS 3.0+ (deprecated 8.0), iPadOS 3.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10), visionOS 1.0+ (deprecated 1.0)"
---

# lock()

*Instance Method*

Attempts to acquire a lock.

**Availability:** iOS 3.0+ (deprecated 8.0), iPadOS 3.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10), visionOS 1.0+ (deprecated 1.0)

```swift
func lock()
```

## Discussion

This method blocks a thread’s execution until the lock can be acquired. An application protects a critical section of code by requiring a thread to acquire a lock before executing the code. Once the critical section is past, the thread relinquishes the lock by invoking unlock.

## See Also

### Deprecated instance methods

- [`addPersistentStore(ofType:configurationName:at:options:)`](addpersistentstore(oftype_configurationname_at_options_)~486770.md) — Adds a specific type of persistent store at the provided location. *(deprecated)*
- [`destroyPersistentStore(at:ofType:options:)`](destroypersistentstore(at_oftype_options_)~869543.md) — Deletes a specific type of persistent store at the provided location. *(deprecated)*
- [`importStore(withIdentifier:fromExternalRecordsDirectoryAt:to:options:ofType:)`](importstore(withidentifier_fromexternalrecordsdirectoryat_to_options_oftype_)~174f99.md) — Creates and populates a store with the external records found at a given URL. *(deprecated)*
- [`migratePersistentStore(_:to:options:withType:)`](migratepersistentstore(__to_options_withtype_)~8c3d2a.md) — Changes the location and, if necessary, the store type of the specified persistent store. *(deprecated)*
- [`replacePersistentStore(at:destinationOptions:withPersistentStoreFrom:sourceOptions:ofType:)`](replacepersistentstore(at_destinationoptions_withpersistentstorefrom_sourceoptions_oftype_)~506c46.md) — Replaces one persistent store with another. *(deprecated)*
- [`tryLock()`](trylock().md) — Attempts to acquire a lock. *(deprecated)*
- [`unlock()`](unlock().md) — Relinquishes a previously acquired lock. *(deprecated)*
- [`perform(_:)`](perform(__)-7jqb~c8b83b.md) — Executes the provided closure asynchronously on the coordinator’s queue. *(deprecated)*
- [`performAndWait(_:)`](performandwait(__)-d3kq~608edf.md) — Executes the provided closure on the coordinator’s queue and waits for it to finish. *(deprecated)*
