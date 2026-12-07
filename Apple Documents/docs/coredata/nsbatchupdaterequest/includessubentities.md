---
title: "includesSubentities"
path: /documentation/coredata/nsbatchupdaterequest/includessubentities
url: https://developer.apple.com/documentation/coredata/nsbatchupdaterequest/includessubentities
kind: property
module: Core Data
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# includesSubentities

*Instance Property*

A Boolean value that indicates whether to update subentities.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var includesSubentities: Bool { get set }
```

## Discussion

The default value is [`true`](../../swift/true.md).

## See Also

### Configuring a Request

- [`entity`](entity.md) — The managed entity to update data for.
- [`entityName`](entityname.md) — The name of the managed entity to update data for.
- [`predicate`](predicate.md) — A predicate that identifies the objects to update.
- [`propertiesToUpdate`](propertiestoupdate.md) — A dictionary of property description pairs that describe the updates.
- [`resultType`](resulttype.md) — The type of result that Core Data returns from the request.
