---
title: "entityDescription(with:)"
path: /documentation/coredata/nspersistenthistorychange/entitydescription(with:)
url: https://developer.apple.com/documentation/coredata/nspersistenthistorychange/entitydescription(with:)
kind: method
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# entityDescription(with:)

*Type Method*

Requests an entity description for the managed object type affected by the change using the provided context.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class func entityDescription(with context: NSManagedObjectContext) -> NSEntityDescription?
```

## Parameters

- `context`: The managed object context for this request.

## Return Value

The entity description ([`NSEntityDescription`](../nsentitydescription.md)) of the persistent history transaction entity.

## See Also

### Inspecting Change Metadata

- [`fetchRequest`](fetchrequest.md) — A fetch request that has the persistent history change as the entity.
- [`entityDescription`](entitydescription.md) — The entity description of the persistent history change entity.
