---
title: "subentities"
path: /documentation/coredata/nsentitydescription/subentities
url: https://developer.apple.com/documentation/coredata/nsentitydescription/subentities
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# subentities

*Instance Property*

An array containing the sub-entities of the receiver.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var subentities: [NSEntityDescription] { get set }
```

## Discussion

The sub-entities are instances of `NSEntityDescription`.

### Special Considerations

Setting the sub-entities raises an exception if the receiver’s model has been used by an object graph manager.

## See Also

### Managing inheritance

- [`subentitiesByName`](subentitiesbyname.md) — A dictionary containing the receiver’s sub-entities.
- [`superentity`](superentity.md) — The super-entity of the receiver.
- [`isKindOf(entity:)`](iskindof(entity_)~205f54.md) — Returns a Boolean value that indicates whether the receiver is a sub-entity of another given entity.
