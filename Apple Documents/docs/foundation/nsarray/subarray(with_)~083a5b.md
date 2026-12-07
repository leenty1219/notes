---
title: "subarray(with:)"
path: /documentation/foundation/nsarray/subarray(with:)
url: https://developer.apple.com/documentation/foundation/nsarray/subarray(with:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# subarray(with:)

*Instance Method*

Returns a new array containing the receiving array’s elements that fall within the limits specified by a given range.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func subarray(with range: NSRange) -> [Any]
```

## Parameters

- `range`: A range within the receiving array’s range of elements.

## Return Value

A new array containing the receiving array’s elements that fall within the limits specified by `range`.

## Discussion

If `range` isn’t within the receiving array’s range of elements, an `NSRangeException` is raised.

For example, the following code example creates an array containing the elements found in the first half of `wholeArray` (assuming `wholeArray` exists).

```objc
NSArray *halfArray;
NSRange theRange;
 
theRange.location = 0;
theRange.length = [wholeArray count] / 2;
 
halfArray = [wholeArray subarrayWithRange:theRange];
```

## See Also

### Deriving New Arrays

- [`adding(_:)`](adding(__)~2866f2.md) — Returns a new array that is a copy of the receiving array with a given object added to the end.
- [`addingObjects(from:)`](addingobjects(from_)~b5f49c.md) — Returns a new array that is a copy of the receiving array with the objects contained in another array added to the end.
- [`filtered(using:)`](filtered(using_)~69aca4.md) — Evaluates a given predicate against each object in the receiving array and returns a new array containing the objects for which the predicate returns true.
