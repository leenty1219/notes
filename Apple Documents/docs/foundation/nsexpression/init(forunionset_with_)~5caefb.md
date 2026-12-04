---
title: "init(forUnionSet:with:)"
path: /documentation/foundation/nsexpression/init(forunionset:with:)
url: https://developer.apple.com/documentation/foundation/nsexpression/init(forunionset:with:)
kind: init
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(forUnionSet:with:)

*Initializer*

Creates an expression object that represents the union of a specified set and collection.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(forUnionSet left: NSExpression, with right: NSExpression)
```

## Parameters

- `left`: An expression that evaluates to an `NSSet` object.
- `right`: An expression that evaluates to a collection object (an instance of `NSArray`, `NSSet`, or `NSDictionary`).

## Return Value

An new `NSExpression` object that represents the union of `left` and `right`.

## See Also

### Creating a Collection Expression

- [`init(forAggregate:)`](init(foraggregate_)~02457e.md) — Creates an aggregate expression for a specified collection.
- [`init(forIntersectSet:with:)`](init(forintersectset_with_)~f406f1.md) — Creates an expression object that represents the intersection of a specified set and collection.
- [`init(forMinusSet:with:)`](init(forminusset_with_)~3a2113.md) — Creates an expression object that represents the subtraction of a specified collection from a specified set.
