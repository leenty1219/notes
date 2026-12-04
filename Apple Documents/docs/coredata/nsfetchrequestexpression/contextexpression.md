---
title: "contextExpression"
path: /documentation/coredata/nsfetchrequestexpression/contextexpression
url: https://developer.apple.com/documentation/coredata/nsfetchrequestexpression/contextexpression
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# contextExpression

*Instance Property*

The expression for the receiver’s managed object context.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var contextExpression: NSExpression { get }
```

## Discussion

The expression must evaluate to an [`NSManagedObjectContext`](../nsmanagedobjectcontext.md) object.

## See Also

### Examining a Fetch Request Expression

- [`requestExpression`](requestexpression.md) — The expression for the receiver’s fetch request.
- [`isCountOnlyRequest`](iscountonlyrequest.md) — Returns a Boolean value that indicates whether the receiver represents a count-only fetch request.
