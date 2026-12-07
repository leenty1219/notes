---
title: "transformingChanges(_:)"
path: /documentation/foundation/nsorderedcollectiondifference/transformingchanges(_:)
url: https://developer.apple.com/documentation/foundation/nsorderedcollectiondifference/transformingchanges(_:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# transformingChanges(_:)

*Instance Method*

Create a new ordered collection difference by mapping over this difference’s members, processing the change objects with the block provided.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func transformingChanges(_ block: (NSOrderedCollectionChange) -> NSOrderedCollectionChange) -> CollectionDifference<Any>
```

## Parameters

- `block`: A block receives an ordered collection change and returns an updated change.

## Return Value

A new ordered collection difference.
