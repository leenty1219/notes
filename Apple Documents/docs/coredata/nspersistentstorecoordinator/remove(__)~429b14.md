---
title: "remove(_:)"
path: /documentation/coredata/nspersistentstorecoordinator/remove(_:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/remove(_:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# remove(_:)

*Instance Method*

Removes the specified persistent store from the coordinator.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func remove(_ store: NSPersistentStore) throws
```

## Parameters

- `store`: A persistent store.

## See Also

### Related Documentation

- [`migratePersistentStore(_:to:options:withType:)`](migratepersistentstore(__to_options_withtype_)~8c3d2a.md) — Changes the location and, if necessary, the store type of the specified persistent store. *(deprecated)*
- [`addPersistentStore(ofType:configurationName:at:options:)`](addpersistentstore(oftype_configurationname_at_options_)~486770.md) — Adds a specific type of persistent store at the provided location. *(deprecated)*

### Adding or removing a store

- [`addPersistentStore(type:configuration:at:options:)`](addpersistentstore(type_configuration_at_options_)~633fea.md) — Adds a specific type of persistent store at the provided location.
- [`addPersistentStore(ofType:configurationName:at:options:)`](addpersistentstore(oftype_configurationname_at_options_)~486770.md) — Adds a specific type of persistent store at the provided location. *(deprecated)*
- [`addPersistentStore(with:completionHandler:)`](addpersistentstore(with_completionhandler_)~10146a.md) — Adds a persistent store using the provided description.
