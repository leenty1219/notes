---
title: "isCountOnlyRequest"
path: /documentation/coredata/nsfetchrequestexpression/iscountonlyrequest
url: https://developer.apple.com/documentation/coredata/nsfetchrequestexpression/iscountonlyrequest
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# isCountOnlyRequest

*Instance Property*

Returns a Boolean value that indicates whether the receiver represents a count-only fetch request.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var isCountOnlyRequest: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if the receiver represents a count-only fetch request, otherwise [`false`](../../swift/false.md). If this method returns [`false`](../../swift/false.md), the managed object context (from the [`contextExpression`](contextexpression.md)) will perform [`fetch(_:)`](../nsmanagedobjectcontext/fetch(__)-38ys1~8337b7.md): with the [`requestExpression`](requestexpression.md); if this method returns [`true`](../../swift/true.md), the managed object context will perform [`count(for:)`](../nsmanagedobjectcontext/count(for_)-93zbm~4d263a.md) with the [`requestExpression`](requestexpression.md).

## See Also

### Examining a Fetch Request Expression

- [`requestExpression`](requestexpression.md) — The expression for the receiver’s fetch request.
- [`contextExpression`](contextexpression.md) — The expression for the receiver’s managed object context.
