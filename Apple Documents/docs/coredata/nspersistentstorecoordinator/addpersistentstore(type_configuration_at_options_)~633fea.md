---
title: "addPersistentStore(type:configuration:at:options:)"
path: /documentation/coredata/nspersistentstorecoordinator/addpersistentstore(type:configuration:at:options:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/addpersistentstore(type:configuration:at:options:)
kind: method
module: Core Data
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# addPersistentStore(type:configuration:at:options:)

*Instance Method*

Adds a specific type of persistent store at the provided location.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
func addPersistentStore(type: NSPersistentStore.StoreType, configuration: String? = nil, at storeURL: URL, options: [AnyHashable : Any]? = nil) throws -> NSPersistentStore
```

## Parameters

- `type`: The store type. For possible values, see [`NSPersistentStore.StoreType`](../nspersistentstore/storetype.md).
- `configuration`: The name of the configuration to use. You must define this configuration in the coordinator’s managed object model.
- `storeURL`: The store’s location.
- `options`: A dictionary containing key-value pairs that specify store behavior and characteristics. For more information, see [Store options](../store-options.md).

## See Also

### Adding or removing a store

- [`addPersistentStore(ofType:configurationName:at:options:)`](addpersistentstore(oftype_configurationname_at_options_)~486770.md) — Adds a specific type of persistent store at the provided location. *(deprecated)*
- [`addPersistentStore(with:completionHandler:)`](addpersistentstore(with_completionhandler_)~10146a.md) — Adds a persistent store using the provided description.
- [`remove(_:)`](remove(__)~429b14.md) — Removes the specified persistent store from the coordinator.
