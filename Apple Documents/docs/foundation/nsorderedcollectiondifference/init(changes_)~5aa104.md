---
title: "init(changes:)"
path: /documentation/foundation/nsorderedcollectiondifference/init(changes:)
url: https://developer.apple.com/documentation/foundation/nsorderedcollectiondifference/init(changes:)
kind: init
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(changes:)

*Initializer*

Creates an ordered collection difference using an array of ordered collection changes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
convenience init(changes: [NSOrderedCollectionChange])
```

## Parameters

- `changes`: An array of ordered collection changes.

## See Also

### Creating a Collection Difference Object

- [`init(insert:insertedObjects:remove:removedObjects:)`](init(insert_insertedobjects_remove_removedobjects_)~14966b.md) — Creates an ordered collection difference from arrays of inserted and removed objects with corresponding sets of indices.
- [`init(insert:insertedObjects:remove:removedObjects:additionalChanges:)`](init(insert_insertedobjects_remove_removedobjects_additionalchanges_)~a3e96f.md) — Creates an ordered collection difference from arrays of inserted and removed objects with corresponding sets of indices, in addition to an array of ordered collection changes.
