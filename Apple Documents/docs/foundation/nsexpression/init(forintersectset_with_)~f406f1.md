---
title: "init(forIntersectSet:with:)"
path: /documentation/foundation/nsexpression/init(forintersectset:with:)
url: https://developer.apple.com/documentation/foundation/nsexpression/init(forintersectset:with:)
kind: init
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(forIntersectSet:with:)

*Initializer*

Creates an expression object that represents the intersection of a specified set and collection.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(forIntersectSet left: NSExpression, with right: NSExpression)
```

## Parameters

- `left`: An expression that evaluates to an `NSSet` object.
- `right`: An expression that evaluates to a collection object (an instance of `NSArray`, `NSSet`, or `NSDictionary`).

## Return Value

A new `NSExpression` object that represents the intersection of `left` and `right`.

## See Also

### Creating a Collection Expression

- [`init(forAggregate:)`](init(foraggregate_)~02457e.md) — Creates an aggregate expression for a specified collection.
- [`init(forUnionSet:with:)`](init(forunionset_with_)~5caefb.md) — Creates an expression object that represents the union of a specified set and collection.
- [`init(forMinusSet:with:)`](init(forminusset_with_)~3a2113.md) — Creates an expression object that represents the subtraction of a specified collection from a specified set.
