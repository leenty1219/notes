---
title: "regularExpressionCheckingResult(ranges:count:regularExpression:)"
path: /documentation/foundation/nstextcheckingresult/regularexpressioncheckingresult(ranges:count:regularexpression:)
url: https://developer.apple.com/documentation/foundation/nstextcheckingresult/regularexpressioncheckingresult(ranges:count:regularexpression:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# regularExpressionCheckingResult(ranges:count:regularExpression:)

*Type Method*

Creates and returns a type checking result with the specified regular expression data.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func regularExpressionCheckingResult(ranges: NSRangePointer, count: Int, regularExpression: NSRegularExpression) -> NSTextCheckingResult
```

## Parameters

- `ranges`: A C array of ranges, which must have at least one element, and the first element represents the overall range.
- `count`: The number of items in the `ranges` array.
- `regularExpression`: The regular expression.

## Return Value

Returns an `NSTextCheckingResult` with the specified [`range`](range.md) and a [`resultType`](resulttype.md) of [`regularExpression`](checkingtype/regularexpression.md).

## See Also

### Text Checking Results for Regular Expressions

- [`regularExpression`](regularexpression.md) — The regular expression of a type checking result.
