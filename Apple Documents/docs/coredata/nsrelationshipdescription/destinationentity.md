---
title: "destinationEntity"
path: /documentation/coredata/nsrelationshipdescription/destinationentity
url: https://developer.apple.com/documentation/coredata/nsrelationshipdescription/destinationentity
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# destinationEntity

*Instance Property*

The type of object the relationship contains.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
unowned(unsafe) var destinationEntity: NSEntityDescription? { get set }
```

## See Also

### Configuring the Destination

- [`inverseRelationship`](inverserelationship.md) — The relationship that represents the inverse of the current relationship.
- [`isOrdered`](isordered.md) — A Boolean value that determines whether the relationship preserves the order of the referenced managed objects.
