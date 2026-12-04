---
title: "entity"
path: /documentation/coredata/nsbatchupdaterequest/entity
url: https://developer.apple.com/documentation/coredata/nsbatchupdaterequest/entity
kind: property
module: Core Data
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# entity

*Instance Property*

The managed entity to update data for.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var entity: NSEntityDescription { get }
```

## See Also

### Configuring a Request

- [`entityName`](entityname.md) — The name of the managed entity to update data for.
- [`includesSubentities`](includessubentities.md) — A Boolean value that indicates whether to update subentities.
- [`predicate`](predicate.md) — A predicate that identifies the objects to update.
- [`propertiesToUpdate`](propertiestoupdate.md) — A dictionary of property description pairs that describe the updates.
- [`resultType`](resulttype.md) — The type of result that Core Data returns from the request.
