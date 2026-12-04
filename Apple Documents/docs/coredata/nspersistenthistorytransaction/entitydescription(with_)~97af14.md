---
title: "entityDescription(with:)"
path: /documentation/coredata/nspersistenthistorytransaction/entitydescription(with:)
url: https://developer.apple.com/documentation/coredata/nspersistenthistorytransaction/entitydescription(with:)
kind: method
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# entityDescription(with:)

*Type Method*

Requests an entity description using the provided context for the managed object type affected by the transaction.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class func entityDescription(with context: NSManagedObjectContext) -> NSEntityDescription?
```

## Parameters

- `context`: The managed object context for this request.

## Return Value

The entity description ([`NSEntityDescription`](../nsentitydescription.md)) of the persistent history transaction entity.

## See Also

### Customizing History Fetch Requests

- [`fetchRequest`](fetchrequest.md) — A fetch request that has the persistent history transaction as the entity.
- [`entityDescription`](entitydescription.md) — The entity description of the persistent history transaction entity.
