---
title: "persistentContainerWithName:"
path: /documentation/coredata/nspersistentcontainer/persistentcontainerwithname:
url: https://developer.apple.com/documentation/coredata/nspersistentcontainer/persistentcontainerwithname:
kind: method
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# persistentContainerWithName:

*Type Method*

Initializes a new persistent container using the provided name for the container.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```occ
+ (instancetype) persistentContainerWithName:(NSString *) name;
```

## Parameters

- `name`: The name of the persistent container.

## Return Value

An initialized persistent container using the passed in name, or `nil` if the container could not be initialized.

## Discussion

This convenience method will invoke [`init(name:)`](init(name_)~532708.md) and returns the initialized persistent container.

## See Also

### Creating a Container

- [`init(name:)`](init(name_)~532708.md) — Creates a container with the specified name.
- [`init(name:managedObjectModel:)`](init(name_managedobjectmodel_)~9dc919.md) — Create a container with the specified name and managed object model.
- [`persistentContainerWithName:managedObjectModel:`](persistentcontainerwithname_managedobjectmodel_~ec15e1.md) — Initializes a new persistent container using the provided name and managed object model.
