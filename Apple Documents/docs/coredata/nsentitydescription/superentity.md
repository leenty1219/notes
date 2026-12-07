---
title: "superentity"
path: /documentation/coredata/nsentitydescription/superentity
url: https://developer.apple.com/documentation/coredata/nsentitydescription/superentity
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# superentity

*Instance Property*

The super-entity of the receiver.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
unowned(unsafe) var superentity: NSEntityDescription? { get }
```

## Discussion

If the receiver has no super-entity, returns `nil`.

## See Also

### Managing inheritance

- [`subentitiesByName`](subentitiesbyname.md) — A dictionary containing the receiver’s sub-entities.
- [`subentities`](subentities.md) — An array containing the sub-entities of the receiver.
- [`isKindOf(entity:)`](iskindof(entity_)~205f54.md) — Returns a Boolean value that indicates whether the receiver is a sub-entity of another given entity.
