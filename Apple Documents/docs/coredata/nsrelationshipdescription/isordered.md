---
title: "isOrdered"
path: /documentation/coredata/nsrelationshipdescription/isordered
url: https://developer.apple.com/documentation/coredata/nsrelationshipdescription/isordered
kind: property
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# isOrdered

*Instance Property*

A Boolean value that determines whether the relationship preserves the order of the referenced managed objects.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var isOrdered: Bool { get set }
```

## Discussion

The default value is [`false`](../../swift/false.md).

## See Also

### Configuring the Destination

- [`inverseRelationship`](inverserelationship.md) — The relationship that represents the inverse of the current relationship.
- [`destinationEntity`](destinationentity.md) — The type of object the relationship contains.
