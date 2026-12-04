---
title: "init(insert:insertedObjects:remove:removedObjects:)"
path: /documentation/foundation/nsorderedcollectiondifference/init(insert:insertedobjects:remove:removedobjects:)
url: https://developer.apple.com/documentation/foundation/nsorderedcollectiondifference/init(insert:insertedobjects:remove:removedobjects:)
kind: init
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(insert:insertedObjects:remove:removedObjects:)

*Initializer*

Creates an ordered collection difference from arrays of inserted and removed objects with corresponding sets of indices.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
convenience init(insert inserts: IndexSet, insertedObjects: [Any]?, remove removes: IndexSet, removedObjects: [Any]?)
```

## Parameters

- `inserts`: An index set that represents the index values to associate with the objects in the provided array of inserted objects.
- `insertedObjects`: An array of objects the ordered collection difference will insert.
- `removes`: An index set that represents the index values to associate with the objects in the provided array of removed objects.
- `removedObjects`: An array of objects the ordered collection difference will remove.

## See Also

### Creating a Collection Difference Object

- [`init(changes:)`](init(changes_)~5aa104.md) — Creates an ordered collection difference using an array of ordered collection changes.
- [`init(insert:insertedObjects:remove:removedObjects:additionalChanges:)`](init(insert_insertedobjects_remove_removedobjects_additionalchanges_)~a3e96f.md) — Creates an ordered collection difference from arrays of inserted and removed objects with corresponding sets of indices, in addition to an array of ordered collection changes.
