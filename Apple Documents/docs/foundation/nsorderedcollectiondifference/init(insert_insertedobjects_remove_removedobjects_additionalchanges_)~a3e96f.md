---
title: "init(insert:insertedObjects:remove:removedObjects:additionalChanges:)"
path: /documentation/foundation/nsorderedcollectiondifference/init(insert:insertedobjects:remove:removedobjects:additionalchanges:)
url: https://developer.apple.com/documentation/foundation/nsorderedcollectiondifference/init(insert:insertedobjects:remove:removedobjects:additionalchanges:)
kind: init
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(insert:insertedObjects:remove:removedObjects:additionalChanges:)

*Initializer*

Creates an ordered collection difference from arrays of inserted and removed objects with corresponding sets of indices, in addition to an array of ordered collection changes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(insert inserts: IndexSet, insertedObjects: [Any]?, remove removes: IndexSet, removedObjects: [Any]?, additionalChanges changes: [NSOrderedCollectionChange])
```

## Parameters

- `inserts`: An index set that represents the index values to associate with the objects in the provided array of inserted objects.
- `insertedObjects`: An array of objects the ordered collection difference will insert.
- `removes`: An index set that represents the index values to associate with the objects in the provided array of removed objects.
- `removedObjects`: An array of objects the ordered collection difference will remove.
- `changes`: An array of ordered collection changes.

## See Also

### Creating a Collection Difference Object

- [`init(changes:)`](init(changes_)~5aa104.md) — Creates an ordered collection difference using an array of ordered collection changes.
- [`init(insert:insertedObjects:remove:removedObjects:)`](init(insert_insertedobjects_remove_removedobjects_)~14966b.md) — Creates an ordered collection difference from arrays of inserted and removed objects with corresponding sets of indices.
