---
title: "persistentStoreDescriptions"
path: /documentation/coredata/nspersistentcontainer/persistentstoredescriptions
url: https://developer.apple.com/documentation/coredata/nspersistentcontainer/persistentstoredescriptions
kind: property
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# persistentStoreDescriptions

*Instance Property*

The descriptions of the container’s persistent stores.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var persistentStoreDescriptions: [NSPersistentStoreDescription] { get set }
```

## Discussion

If you want to override the type (or types) of persistent store(s) used by the persistent container, you can set this property with an array of [`NSPersistentStoreDescription`](../nspersistentstoredescription.md) objects.

If you will be configuring custom persistent store descriptions, you must set this property before calling [`loadPersistentStores(completionHandler:)`](loadpersistentstores(completionhandler_)~3d9c85.md).

## See Also

### Managing Persistent Stores

- [`loadPersistentStores(completionHandler:)`](loadpersistentstores(completionhandler_)~3d9c85.md) — Loads the persistent stores.
