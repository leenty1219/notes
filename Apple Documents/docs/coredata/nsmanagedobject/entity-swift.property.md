---
title: "entity"
path: /documentation/coredata/nsmanagedobject/entity-swift.property
url: https://developer.apple.com/documentation/coredata/nsmanagedobject/entity-swift.property
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# entity

*Instance Property*

The entity description of the managed object.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var entity: NSEntityDescription { get }
```

## Discussion

If the receiver is a fault, accessing this property does not cause it to fire.

## See Also

### Getting a Managed Object’s Identity

- [`objectID`](objectid.md) — The object ID of the managed object.
- [`entity()`](entity().md) — Returns the entity description that is associated with this subclass.
