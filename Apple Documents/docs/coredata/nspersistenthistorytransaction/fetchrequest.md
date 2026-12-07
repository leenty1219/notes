---
title: "fetchRequest"
path: /documentation/coredata/nspersistenthistorytransaction/fetchrequest
url: https://developer.apple.com/documentation/coredata/nspersistenthistorytransaction/fetchrequest
kind: property
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# fetchRequest

*Type Property*

A fetch request that has the persistent history transaction as the entity.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class var fetchRequest: NSFetchRequest<any NSFetchRequestResult>? { get }
```

## See Also

### Customizing History Fetch Requests

- [`entityDescription`](entitydescription.md) — The entity description of the persistent history transaction entity.
- [`entityDescription(with:)`](entitydescription(with_)~97af14.md) — Requests an entity description using the provided context for the managed object type affected by the transaction.
