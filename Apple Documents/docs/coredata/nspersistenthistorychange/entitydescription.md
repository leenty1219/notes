---
title: "entityDescription"
path: /documentation/coredata/nspersistenthistorychange/entitydescription
url: https://developer.apple.com/documentation/coredata/nspersistenthistorychange/entitydescription
kind: property
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# entityDescription

*Type Property*

The entity description of the persistent history change entity.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class var entityDescription: NSEntityDescription? { get }
```

## Discussion

The entity description of a [`NSPersistentHistoryChange`](../nspersistenthistorychange.md), includes its properties, which can be useful for filtering your persistent history change request.

## See Also

### Inspecting Change Metadata

- [`fetchRequest`](fetchrequest.md) — A fetch request that has the persistent history change as the entity.
- [`entityDescription(with:)`](entitydescription(with_)~97af14.md) — Requests an entity description for the managed object type affected by the change using the provided context.
