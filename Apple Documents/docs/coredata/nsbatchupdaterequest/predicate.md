---
title: "predicate"
path: /documentation/coredata/nsbatchupdaterequest/predicate
url: https://developer.apple.com/documentation/coredata/nsbatchupdaterequest/predicate
kind: property
module: Core Data
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# predicate

*Instance Property*

A predicate that identifies the objects to update.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var predicate: NSPredicate? { get set }
```

## See Also

### Configuring a Request

- [`entity`](entity.md) — The managed entity to update data for.
- [`entityName`](entityname.md) — The name of the managed entity to update data for.
- [`includesSubentities`](includessubentities.md) — A Boolean value that indicates whether to update subentities.
- [`propertiesToUpdate`](propertiestoupdate.md) — A dictionary of property description pairs that describe the updates.
- [`resultType`](resulttype.md) — The type of result that Core Data returns from the request.
