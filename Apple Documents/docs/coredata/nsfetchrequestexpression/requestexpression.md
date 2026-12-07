---
title: "requestExpression"
path: /documentation/coredata/nsfetchrequestexpression/requestexpression
url: https://developer.apple.com/documentation/coredata/nsfetchrequestexpression/requestexpression
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# requestExpression

*Instance Property*

The expression for the receiver’s fetch request.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var requestExpression: NSExpression { get }
```

## Discussion

The expression must evaluate to an [`NSFetchRequest`](../nsfetchrequest.md) object.

## See Also

### Examining a Fetch Request Expression

- [`contextExpression`](contextexpression.md) — The expression for the receiver’s managed object context.
- [`isCountOnlyRequest`](iscountonlyrequest.md) — Returns a Boolean value that indicates whether the receiver represents a count-only fetch request.
