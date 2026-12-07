---
title: "managedObjectContextDidRegisterObjects(with:)"
path: /documentation/coredata/nsincrementalstore/managedobjectcontextdidregisterobjects(with:)
url: https://developer.apple.com/documentation/coredata/nsincrementalstore/managedobjectcontextdidregisterobjects(with:)
kind: method
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# managedObjectContextDidRegisterObjects(with:)

*Instance Method*

Indicates that objects identified by a given array of object IDs are in use in a managed object context.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func managedObjectContextDidRegisterObjects(with objectIDs: [NSManagedObjectID])
```

## Parameters

- `objectIDs`: An array of object IDs.

## Discussion

This method and [`managedObjectContextDidUnregisterObjects(with:)`](managedobjectcontextdidunregisterobjects(with_)~6a561a.md) allow managed object contexts to communicate interest in the row data of specific objects in a manner akin to reference counting. For more details, see [`managedObjectContextDidUnregisterObjects(with:)`](managedobjectcontextdidunregisterobjects(with_)~6a561a.md).

## See Also

### Responding to Context Changes

- [`managedObjectContextDidUnregisterObjects(with:)`](managedobjectcontextdidunregisterobjects(with_)~6a561a.md) — Indicates that objects identified by a given array of object IDs are no longer being used by a managed object context.
