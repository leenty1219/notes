---
title: "entity"
path: /documentation/coredata/nsmanagedobjectid/entity
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectid/entity
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# entity

*Instance Property*

The entity description associated with the object ID.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var entity: NSEntityDescription { get }
```

## See Also

### Related Documentation

- [Core Data Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreData/index.html#//apple_ref/doc/uid/TP40001075)
- [`entity`](../nsmanagedobject/entity-swift.property.md) — The entity description of the managed object.

### Getting Managed Object ID Information

- [`isTemporaryID`](istemporaryid.md) — A Boolean value that indicates whether the object ID is temporary.
- [`persistentStore`](persistentstore.md) — The persistent store that fetched the object for the object ID.
- [`uriRepresentation()`](urirepresentation().md) — Returns a URI that provides an archiveable reference to the object for the object ID.
