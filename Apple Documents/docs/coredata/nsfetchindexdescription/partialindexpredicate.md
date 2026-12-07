---
title: "partialIndexPredicate"
path: /documentation/coredata/nsfetchindexdescription/partialindexpredicate
url: https://developer.apple.com/documentation/coredata/nsfetchindexdescription/partialindexpredicate
kind: property
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# partialIndexPredicate

*Instance Property*

A predicate that selects rows for indexing, if the index is a partial index.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
@NSCopying var partialIndexPredicate: NSPredicate? { get set }
```

## See Also

### Inspecting an Index Description

- [`elements`](elements.md) — An array of fetch index element descriptions.
- [`entity`](entity.md) — The entity description for the fetch index description.
- [`name`](name.md) — The name of the fetch index description.
