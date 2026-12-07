---
title: "init(name:managedObjectModel:)"
path: /documentation/coredata/nspersistentcontainer/init(name:managedobjectmodel:)
url: https://developer.apple.com/documentation/coredata/nspersistentcontainer/init(name:managedobjectmodel:)
kind: init
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# init(name:managedObjectModel:)

*Initializer*

Create a container with the specified name and managed object model.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
init(name: String, managedObjectModel model: NSManagedObjectModel)
```

## Parameters

- `name`: The name used by the persistent container.
- `model`: The managed object model to be used by the persistent container.

## Return Value

A persistent container initialized with the given name and model.

## Discussion

By default, the provided name value of the container is used as the name of the persisent store associated with the container. Passing in the [`NSManagedObjectModel`](../nsmanagedobjectmodel.md) object overrides the lookup of the model by the provided name value.

## See Also

### Creating a Container

- [`init(name:)`](init(name_)~532708.md) — Creates a container with the specified name.
