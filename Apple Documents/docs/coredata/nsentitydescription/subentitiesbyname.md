---
title: "subentitiesByName"
path: /documentation/coredata/nsentitydescription/subentitiesbyname
url: https://developer.apple.com/documentation/coredata/nsentitydescription/subentitiesbyname
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# subentitiesByName

*Instance Property*

A dictionary containing the receiver’s sub-entities.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var subentitiesByName: [String : NSEntityDescription] { get }
```

## Return Value

The keys in the dictionary are the sub-entity names, the corresponding values are instances of `NSEntityDescription`.

## See Also

### Managing inheritance

- [`subentities`](subentities.md) — An array containing the sub-entities of the receiver.
- [`superentity`](superentity.md) — The super-entity of the receiver.
- [`isKindOf(entity:)`](iskindof(entity_)~205f54.md) — Returns a Boolean value that indicates whether the receiver is a sub-entity of another given entity.
