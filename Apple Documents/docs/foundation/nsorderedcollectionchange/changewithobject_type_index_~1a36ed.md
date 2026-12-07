---
title: "changeWithObject:type:index:"
path: /documentation/foundation/nsorderedcollectionchange/changewithobject:type:index:
url: https://developer.apple.com/documentation/foundation/nsorderedcollectionchange/changewithobject:type:index:
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# changeWithObject:type:index:

*Type Method*

Creates an change object that represents inserting or removing an object from an ordered collection at a specific index.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```occ
+ (NSOrderedCollectionChange<id> *) changeWithObject:(ObjectType) anObject type:(NSCollectionChangeType) type index:(NSUInteger) index;
```

## Parameters

- `anObject`: An object to be removed or inserted by the change.
- `type`: The type of change
- `index`: The index location within an ordered collection where the change applies.

## Return Value

An object that represents an indexed change to an ordered collection and references the object to be inserted or removed.

## See Also

### Creating a Change

- [`init(object:type:index:)`](init(object_type_index_)~eb95d1.md) — Creates a change object that represents inserting or removing an object from an ordered collection at a specific index.
- [`init(object:type:index:associatedIndex:)`](init(object_type_index_associatedindex_)~c655b5.md) — Creates a change object that represents inserting, removing, or moving an object from an ordered collection at a specific index.
- [`changeWithObject:type:index:associatedIndex:`](changewithobject_type_index_associatedindex_~93aaf3.md) — Creates an change object that represents inserting or removing an object from an ordered collection at a specific index, matched with an associated location that infers a move within the collection.
