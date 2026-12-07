---
title: "resultType"
path: /documentation/coredata/nsbatchupdaterequest/resulttype
url: https://developer.apple.com/documentation/coredata/nsbatchupdaterequest/resulttype
kind: property
module: Core Data
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# resultType

*Instance Property*

The type of result that Core Data returns from the request.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var resultType: NSBatchUpdateRequestResultType { get set }
```

## See Also

### Configuring a Request

- [`entity`](entity.md) — The managed entity to update data for.
- [`entityName`](entityname.md) — The name of the managed entity to update data for.
- [`includesSubentities`](includessubentities.md) — A Boolean value that indicates whether to update subentities.
- [`predicate`](predicate.md) — A predicate that identifies the objects to update.
- [`propertiesToUpdate`](propertiestoupdate.md) — A dictionary of property description pairs that describe the updates.
