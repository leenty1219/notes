---
title: "init(object:type:index:)"
path: /documentation/foundation/nsorderedcollectionchange/init(object:type:index:)
url: https://developer.apple.com/documentation/foundation/nsorderedcollectionchange/init(object:type:index:)
kind: init
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(object:type:index:)

*Initializer*

Creates a change object that represents inserting or removing an object from an ordered collection at a specific index.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
convenience init(object anObject: Any?, type: NSCollectionChangeType, index: Int)
```

## Parameters

- `anObject`: An optional object the change will remove or insert.
- `type`: The type of change.
- `index`: The index location within an ordered collection where the change applies.

## See Also

### Creating a Change

- [`init(object:type:index:associatedIndex:)`](init(object_type_index_associatedindex_)~c655b5.md) — Creates a change object that represents inserting, removing, or moving an object from an ordered collection at a specific index.
