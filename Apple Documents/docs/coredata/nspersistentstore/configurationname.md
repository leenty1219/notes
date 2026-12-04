---
title: "configurationName"
path: /documentation/coredata/nspersistentstore/configurationname
url: https://developer.apple.com/documentation/coredata/nspersistentstore/configurationname
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# configurationName

*Instance Property*

The name of the managed object model configuration that creates the persistent store.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var configurationName: String { get }
```

## See Also

### Getting Store Configuration

- [`options`](options.md) — The options that Core Data uses to create the store.
- [`persistentStoreCoordinator`](persistentstorecoordinator.md) — The persistent store coordinator that loads the persistent store.
- [`type`](type.md) — The type string of the persistent store.
- [`NSPersistentStore.StoreType`](storetype.md) — The types of persistent stores that Core Data supports.
- [Persistent Store Types](../persistent-store-types.md) — Persist data through the available store types.
