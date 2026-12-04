---
title: "fetchRequest"
path: /documentation/coredata/nspersistenthistorychange/fetchrequest
url: https://developer.apple.com/documentation/coredata/nspersistenthistorychange/fetchrequest
kind: property
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# fetchRequest

*Type Property*

A fetch request that has the persistent history change as the entity.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class var fetchRequest: NSFetchRequest<any NSFetchRequestResult>? { get }
```

## See Also

### Inspecting Change Metadata

- [`entityDescription`](entitydescription.md) — The entity description of the persistent history change entity.
- [`entityDescription(with:)`](entitydescription(with_)~97af14.md) — Requests an entity description for the managed object type affected by the change using the provided context.
