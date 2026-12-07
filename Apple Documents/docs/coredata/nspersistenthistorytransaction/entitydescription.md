---
title: "entityDescription"
path: /documentation/coredata/nspersistenthistorytransaction/entitydescription
url: https://developer.apple.com/documentation/coredata/nspersistenthistorytransaction/entitydescription
kind: property
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# entityDescription

*Type Property*

The entity description of the persistent history transaction entity.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class var entityDescription: NSEntityDescription? { get }
```

## Discussion

The entity description of [`NSPersistentHistoryTransaction`](../nspersistenthistorytransaction.md) lists the properties of the persistent history change. This can be useful for filtering your request.

## See Also

### Customizing History Fetch Requests

- [`fetchRequest`](fetchrequest.md) — A fetch request that has the persistent history transaction as the entity.
- [`entityDescription(with:)`](entitydescription(with_)~97af14.md) — Requests an entity description using the provided context for the managed object type affected by the transaction.
