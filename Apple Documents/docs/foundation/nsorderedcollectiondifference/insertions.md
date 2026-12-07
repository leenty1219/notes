---
title: "insertions"
path: /documentation/foundation/nsorderedcollectiondifference/insertions
url: https://developer.apple.com/documentation/foundation/nsorderedcollectiondifference/insertions
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# insertions

*Instance Property*

A collection of insertion change objects.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var insertions: [NSOrderedCollectionChange] { get }
```

## See Also

### Accessing Changes

- [`hasChanges`](haschanges.md) — A Boolean value that indicates if the difference has changes.
- [`removals`](removals.md) — A collection of removal change objects.
- [`NSOrderedCollectionChange`](../nsorderedcollectionchange.md) — An object that represents an indexed change within an ordered collection.
- [`NSCollectionChangeType`](../nscollectionchangetype.md) — The type of change represented in computing the difference of an ordered collection.
