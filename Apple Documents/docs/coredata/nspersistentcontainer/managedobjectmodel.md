---
title: "managedObjectModel"
path: /documentation/coredata/nspersistentcontainer/managedobjectmodel
url: https://developer.apple.com/documentation/coredata/nspersistentcontainer/managedobjectmodel
kind: property
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# managedObjectModel

*Instance Property*

The container’s managed object model.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var managedObjectModel: NSManagedObjectModel { get }
```

## Mentioned in

- [Setting up a Core Data stack](../setting-up-a-core-data-stack.md)

## Discussion

This property contains a reference to the [`NSManagedObjectModel`](../nsmanagedobjectmodel.md) object associated with this persistent container.

## See Also

### Getting the Container’s Configuration

- [`name`](name.md) — The container’s name.
- [`persistentStoreCoordinator`](persistentstorecoordinator.md) — The container’s persistent store coordinator.
