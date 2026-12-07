---
title: "subscript(_:)"
path: /documentation/foundation/nsarray/subscript(_:)
url: https://developer.apple.com/documentation/foundation/nsarray/subscript(_:)
kind: subscript
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# subscript(_:)

*Instance Subscript*

Returns the object at the specified index.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
subscript(idx: Int) -> Any { get }
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
subscript(idx: Int) -> Any { get set }
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `idx`: An index within the bounds of the array.

## Return Value

The object located at `idx`.

## Discussion

This method has the same behavior as the [`object(at:)`](object(at_)~332492.md) method.

If `idx` is beyond the end of the array (that is, if `idx` is greater than or equal to the value returned by `count`), an [`rangeException`](../nsexceptionname/rangeexception.md) is raised.

You shouldn’t need to call this method directly. Instead, this method is called when accessing an object by index using subscripting.

```objc
id value = array[3]; // equivalent to [array objectAtIndex:3]
```

## See Also

### Querying an Array

- [`contains(_:)`](contains(__)~6f3567.md) — Returns a Boolean value that indicates whether a given object is present in the array.
- [`count`](count.md) — The number of objects in the array.
- [`firstObject`](firstobject.md) — The first object in the array.
- [`lastObject`](lastobject.md) — The last object in the array.
- [`object(at:)`](object(at_)~332492.md) — Returns the object located at the specified index.
- [`objects(at:)`](objects(at_)~6cc4ef.md) — Returns an array containing the objects in the array at the indexes specified by a given index set.
- [`objectEnumerator()`](objectenumerator().md) — Returns an enumerator object that lets you access each object in the array.
- [`reverseObjectEnumerator()`](reverseobjectenumerator().md) — Returns an enumerator object that lets you access each object in the array, in reverse order.
