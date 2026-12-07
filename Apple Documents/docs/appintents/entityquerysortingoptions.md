---
title: "EntityQuerySortingOptions"
path: /documentation/appintents/entityquerysortingoptions
url: https://developer.apple.com/documentation/appintents/entityquerysortingoptions
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# EntityQuerySortingOptions

*Structure*

The potential properties you can use to sort the results of a query.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct EntityQuerySortingOptions<Entity> where Entity : AppEntity
```

## Topics

### Creating the sorting options

- [`init(content:)`](entityquerysortingoptions/init(content_)~f6279a.md)
- [`EntityQuerySortingOptionsBuilder`](entityquerysortingoptionsbuilder.md) — A result builder that allows you to declaratively describe the sorting options for an entity query.

### Getting the sorting options

- [`subscript(_:)`](entityquerysortingoptions/subscript(__)~a99b68.md)

### Initializers

- [`init()`](entityquerysortingoptions/init().md)

## See Also

### Sort options

- [`EntityQuerySortableByProperty`](entityquerysortablebyproperty.md) — Details about a specific property you use to sort the query results.
- [`EntityQuerySort`](entityquerysort.md) — The properties to use to sort the results when the query runs.
