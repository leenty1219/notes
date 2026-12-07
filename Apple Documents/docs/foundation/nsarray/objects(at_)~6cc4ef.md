---
title: "objects(at:)"
path: /documentation/foundation/nsarray/objects(at:)
url: https://developer.apple.com/documentation/foundation/nsarray/objects(at:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# objects(at:)

*Instance Method*

Returns an array containing the objects in the array at the indexes specified by a given index set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func objects(at indexes: IndexSet) -> [Any]
```

## Return Value

An array containing the objects in the array at the indexes specified by `indexes`.

## Discussion

The returned objects are in the ascending order of their indexes in `indexes`, so that object in returned array with higher index in indexes will follow the object with smaller index in `indexes`.

Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if any location in `indexes` exceeds the bounds of the array, `indexes` is `nil`.

## See Also

### Querying an Array

- [`contains(_:)`](contains(__)~6f3567.md) — Returns a Boolean value that indicates whether a given object is present in the array.
- [`count`](count.md) — The number of objects in the array.
- [`firstObject`](firstobject.md) — The first object in the array.
- [`lastObject`](lastobject.md) — The last object in the array.
- [`object(at:)`](object(at_)~332492.md) — Returns the object located at the specified index.
- [`subscript(_:)`](subscript(__)~a99b68.md) — Returns the object at the specified index.
- [`objectEnumerator()`](objectenumerator().md) — Returns an enumerator object that lets you access each object in the array.
- [`reverseObjectEnumerator()`](reverseobjectenumerator().md) — Returns an enumerator object that lets you access each object in the array, in reverse order.
