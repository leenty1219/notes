---
title: "entity"
path: /documentation/coredata/nsfetchindexdescription/entity
url: https://developer.apple.com/documentation/coredata/nsfetchindexdescription/entity
kind: property
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# entity

*Instance Property*

The entity description for the fetch index description.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
unowned(unsafe) var entity: NSEntityDescription? { get }
```

## See Also

### Inspecting an Index Description

- [`elements`](elements.md) — An array of fetch index element descriptions.
- [`name`](name.md) — The name of the fetch index description.
- [`partialIndexPredicate`](partialindexpredicate.md) — A predicate that selects rows for indexing, if the index is a partial index.
