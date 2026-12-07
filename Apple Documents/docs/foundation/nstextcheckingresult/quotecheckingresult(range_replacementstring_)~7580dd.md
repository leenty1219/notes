---
title: "quoteCheckingResult(range:replacementString:)"
path: /documentation/foundation/nstextcheckingresult/quotecheckingresult(range:replacementstring:)
url: https://developer.apple.com/documentation/foundation/nstextcheckingresult/quotecheckingresult(range:replacementstring:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# quoteCheckingResult(range:replacementString:)

*Type Method*

Creates and returns a text checking result with the specified quote-balanced replacement string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func quoteCheckingResult(range: NSRange, replacementString: String) -> NSTextCheckingResult
```

## Parameters

- `range`: The range of the detected result.
- `replacementString`: The replacement string.

## Return Value

Returns an `NSTextCheckingResult` with the specified [`range`](range.md) and a [`resultType`](resulttype.md) of [`quote`](checkingtype/quote.md).

## See Also

### Text Checking Results for Typography

- [`dashCheckingResult(range:replacementString:)`](dashcheckingresult(range_replacementstring_)~449b4a.md) — Creates and returns a text checking result with the specified dash corrected replacement string.
