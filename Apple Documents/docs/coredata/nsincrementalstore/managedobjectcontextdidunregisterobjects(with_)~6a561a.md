---
title: "managedObjectContextDidUnregisterObjects(with:)"
path: /documentation/coredata/nsincrementalstore/managedobjectcontextdidunregisterobjects(with:)
url: https://developer.apple.com/documentation/coredata/nsincrementalstore/managedobjectcontextdidunregisterobjects(with:)
kind: method
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# managedObjectContextDidUnregisterObjects(with:)

*Instance Method*

Indicates that objects identified by a given array of object IDs are no longer being used by a managed object context.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func managedObjectContextDidUnregisterObjects(with objectIDs: [NSManagedObjectID])
```

## Parameters

- `objectIDs`: An array of object IDs.

## Discussion

This method is the counterpart to [`managedObjectContextDidRegisterObjects(with:)`](managedobjectcontextdidregisterobjects(with_)~322ecb.md).

Passing an object ID in the object IDs array of [`managedObjectContextDidRegisterObjects(with:)`](managedobjectcontextdidregisterobjects(with_)~322ecb.md) is akin to incrementing the object ID’s reference count by 1; passing an object ID in the object IDs array of [`managedObjectContextDidUnregisterObjects(with:)`](managedobjectcontextdidunregisterobjects(with_)~6a561a.md) is akin to decrementing the object ID’s reference count by 1. It is only when an object ID’s reference count is 0 that no contexts indicate that they are using the corresponding managed object. (Object IDs start with a reference count of 0.)

For example, if the register methods is invoked on two occasions when the object IDs array contains a given object ID, and the unregister method is invoked once when the object IDs array contains that object ID, then a context is still using the object with the given ID.

## See Also

### Responding to Context Changes

- [`managedObjectContextDidRegisterObjects(with:)`](managedobjectcontextdidregisterobjects(with_)~322ecb.md) — Indicates that objects identified by a given array of object IDs are in use in a managed object context.
