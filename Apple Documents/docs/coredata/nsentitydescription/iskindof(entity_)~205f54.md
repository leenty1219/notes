---
title: "isKindOf(entity:)"
path: /documentation/coredata/nsentitydescription/iskindof(entity:)
url: https://developer.apple.com/documentation/coredata/nsentitydescription/iskindof(entity:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# isKindOf(entity:)

*Instance Method*

Returns a Boolean value that indicates whether the receiver is a sub-entity of another given entity.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func isKindOf(entity: NSEntityDescription) -> Bool
```

## Parameters

- `entity`: An entity.

## Return Value

[`true`](../../swift/true.md) if the receiver is a sub-entity of `entity`, otherwise [`false`](../../swift/false.md).

## See Also

### Managing inheritance

- [`subentitiesByName`](subentitiesbyname.md) — A dictionary containing the receiver’s sub-entities.
- [`subentities`](subentities.md) — An array containing the sub-entities of the receiver.
- [`superentity`](superentity.md) — The super-entity of the receiver.
