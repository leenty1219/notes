---
title: "init(name:)"
path: /documentation/coredata/nspersistentcontainer/init(name:)
url: https://developer.apple.com/documentation/coredata/nspersistentcontainer/init(name:)
kind: init
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# init(name:)

*Initializer*

Creates a container with the specified name.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
convenience init(name: String)
```

## Parameters

- `name`: The name of the [`NSPersistentContainer`](../nspersistentcontainer.md) object.

## Return Value

A persistent container initialized with the given name.

## Discussion

By default, the provided name value is used to name the persistent store and is used to look up the name of the [`NSManagedObjectModel`](../nsmanagedobjectmodel.md) object to be used with the [`NSPersistentContainer`](../nspersistentcontainer.md) object.

## See Also

### Creating a Container

- [`init(name:managedObjectModel:)`](init(name_managedobjectmodel_)~9dc919.md) — Create a container with the specified name and managed object model.
