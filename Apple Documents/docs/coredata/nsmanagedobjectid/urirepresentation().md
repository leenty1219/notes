---
title: "uriRepresentation()"
path: /documentation/coredata/nsmanagedobjectid/urirepresentation()
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectid/urirepresentation()
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# uriRepresentation()

*Instance Method*

Returns a URI that provides an archiveable reference to the object for the object ID.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func uriRepresentation() -> URL
```

## Return Value

An `NSURL` object containing a URI that provides an archiveable reference to the object which the receiver represents.

## Discussion

If the corresponding managed object has not yet been saved, the object ID (and hence URI) is a temporary value that will change when the corresponding managed object is saved.

## See Also

### Related Documentation

- [`managedObjectID(forURIRepresentation:)`](../nspersistentstorecoordinator/managedobjectid(forurirepresentation_)~904ff1.md) — Returns the object identifier for the specified URI representation.
- [`object(with:)`](../nsmanagedobjectcontext/object(with_)~771f00.md) — Returns either an existing object from the context or a fault that represents that object.

### Getting Managed Object ID Information

- [`entity`](entity.md) — The entity description associated with the object ID.
- [`isTemporaryID`](istemporaryid.md) — A Boolean value that indicates whether the object ID is temporary.
- [`persistentStore`](persistentstore.md) — The persistent store that fetched the object for the object ID.
