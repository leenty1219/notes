---
title: "entity()"
path: /documentation/coredata/nsmanagedobject/entity()
url: https://developer.apple.com/documentation/coredata/nsmanagedobject/entity()
kind: method
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# entity()

*Type Method*

Returns the entity description that is associated with this subclass.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class func entity() -> NSEntityDescription
```

## Discussion

This method is only legal to call on subclasses of `NSManagedObject` that represent a single entity in the model.

## See Also

### Getting a Managed Object’s Identity

- [`entity`](entity-swift.property.md) — The entity description of the managed object.
- [`objectID`](objectid.md) — The object ID of the managed object.
