---
title: "EntityQuerySort"
path: /documentation/appintents/entityquerysort
url: https://developer.apple.com/documentation/appintents/entityquerysort
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# EntityQuerySort

*Structure*

The properties to use to sort the results when the query runs.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct EntityQuerySort<Entity> where Entity : AppEntity
```

## Topics

### Getting the property details

- [`by`](entityquerysort/by.md)

### Getting the sort order

- [`order`](entityquerysort/order.md)
- [`EntityQuerySort.Ordering`](entityquerysort/ordering.md)

## See Also

### Sort options

- [`EntityQuerySortingOptions`](entityquerysortingoptions.md) — The potential properties you can use to sort the results of a query.
- [`EntityQuerySortableByProperty`](entityquerysortablebyproperty.md) — Details about a specific property you use to sort the query results.
