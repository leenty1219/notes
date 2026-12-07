---
title: "init(forAggregate:)"
path: /documentation/foundation/nsexpression/init(foraggregate:)
url: https://developer.apple.com/documentation/foundation/nsexpression/init(foraggregate:)
kind: init
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(forAggregate:)

*Initializer*

Creates an aggregate expression for a specified collection.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(forAggregate subexpressions: [NSExpression])
```

## Parameters

- `subexpressions`: A collection object (an instance of `NSArray`, `NSSet`, or `NSDictionary`) that contains further expressions.

## Return Value

A new expression that contains the expressions in `collection`.

## See Also

### Creating a Collection Expression

- [`init(forUnionSet:with:)`](init(forunionset_with_)~5caefb.md) — Creates an expression object that represents the union of a specified set and collection.
- [`init(forIntersectSet:with:)`](init(forintersectset_with_)~f406f1.md) — Creates an expression object that represents the intersection of a specified set and collection.
- [`init(forMinusSet:with:)`](init(forminusset_with_)~3a2113.md) — Creates an expression object that represents the subtraction of a specified collection from a specified set.
