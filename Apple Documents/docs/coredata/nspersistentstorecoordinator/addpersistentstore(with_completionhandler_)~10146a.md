---
title: "addPersistentStore(with:completionHandler:)"
path: /documentation/coredata/nspersistentstorecoordinator/addpersistentstore(with:completionhandler:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/addpersistentstore(with:completionhandler:)
kind: method
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# addPersistentStore(with:completionHandler:)

*Instance Method*

Adds a persistent store using the provided description.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func addPersistentStore(with storeDescription: NSPersistentStoreDescription, completionHandler block: @escaping (NSPersistentStoreDescription, (any Error)?) -> Void)
```

## Parameters

- `storeDescription`: A description object used to create and load a persistent store.
- `block`: The completion handler block that’s invoked after the store is added.

## See Also

### Adding or removing a store

- [`addPersistentStore(type:configuration:at:options:)`](addpersistentstore(type_configuration_at_options_)~633fea.md) — Adds a specific type of persistent store at the provided location.
- [`addPersistentStore(ofType:configurationName:at:options:)`](addpersistentstore(oftype_configurationname_at_options_)~486770.md) — Adds a specific type of persistent store at the provided location. *(deprecated)*
- [`remove(_:)`](remove(__)~429b14.md) — Removes the specified persistent store from the coordinator.
