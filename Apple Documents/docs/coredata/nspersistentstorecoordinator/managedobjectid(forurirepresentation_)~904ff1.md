---
title: "managedObjectID(forURIRepresentation:)"
path: /documentation/coredata/nspersistentstorecoordinator/managedobjectid(forurirepresentation:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/managedobjectid(forurirepresentation:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# managedObjectID(forURIRepresentation:)

*Instance Method*

Returns the object identifier for the specified URI representation.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func managedObjectID(forURIRepresentation url: URL) -> NSManagedObjectID?
```

## Parameters

- `url`: An URL object containing a URI that specify a managed object.

## Return Value

An object ID for the object specified by `url`.

## Discussion

The URI representation contains a UUID of the store the ID is coming from, and the coordinator can match it against the stores added to it.

## See Also

### Related Documentation

- [`object(with:)`](../nsmanagedobjectcontext/object(with_)~771f00.md) — Returns either an existing object from the context or a fault that represents that object.
- [`uriRepresentation()`](../nsmanagedobjectid/urirepresentation().md) — Returns a URI that provides an archiveable reference to the object for the object ID.
