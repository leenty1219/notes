---
title: "persistentContainerWithName:managedObjectModel:"
path: /documentation/coredata/nspersistentcontainer/persistentcontainerwithname:managedobjectmodel:
url: https://developer.apple.com/documentation/coredata/nspersistentcontainer/persistentcontainerwithname:managedobjectmodel:
kind: method
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# persistentContainerWithName:managedObjectModel:

*Type Method*

Initializes a new persistent container using the provided name and managed object model.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```occ
+ (instancetype) persistentContainerWithName:(NSString *) name managedObjectModel:(NSManagedObjectModel *) model;
```

## Parameters

- `name`: Name of the persistent container.
- `model`: The [`NSManagedObjectModel`](../nsmanagedobjectmodel.md) object to be used by the persistent container.

## Return Value

An initialized persistent container using the passed in name and model; or `nil` if the container could not be initialized.

## Discussion

This method invokes [`init(name:managedObjectModel:)`](init(name_managedobjectmodel_)~9dc919.md) and returns the initialized persistent container. This method uses the provided [`NSManagedObjectModel`](../nsmanagedobjectmodel.md) object, whereas [`persistentContainerWithName:`](persistentcontainerwithname_~7faf44.md) searches the application bundle for a model with the passed in name.

## See Also

### Creating a Container

- [`init(name:)`](init(name_)~532708.md) — Creates a container with the specified name.
- [`init(name:managedObjectModel:)`](init(name_managedobjectmodel_)~9dc919.md) — Create a container with the specified name and managed object model.
- [`persistentContainerWithName:`](persistentcontainerwithname_~7faf44.md) — Initializes a new persistent container using the provided name for the container.
