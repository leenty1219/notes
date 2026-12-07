---
title: "EntityQuerySortableByProperty"
path: /documentation/appintents/entityquerysortablebyproperty
url: https://developer.apple.com/documentation/appintents/entityquerysortablebyproperty
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# EntityQuerySortableByProperty

*Structure*

Details about a specific property you use to sort the query results.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct EntityQuerySortableByProperty<Entity> where Entity : AppEntity
```

## Topics

### Creating the sort option

- [`init(_:)`](entityquerysortablebyproperty/init(__)~00a2b9.md)

## See Also

### Sort options

- [`EntityQuerySortingOptions`](entityquerysortingoptions.md) — The potential properties you can use to sort the results of a query.
- [`EntityQuerySort`](entityquerysort.md) — The properties to use to sort the results when the query runs.
