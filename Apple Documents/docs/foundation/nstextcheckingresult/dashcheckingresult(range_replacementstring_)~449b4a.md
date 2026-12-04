---
title: "dashCheckingResult(range:replacementString:)"
path: /documentation/foundation/nstextcheckingresult/dashcheckingresult(range:replacementstring:)
url: https://developer.apple.com/documentation/foundation/nstextcheckingresult/dashcheckingresult(range:replacementstring:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dashCheckingResult(range:replacementString:)

*Type Method*

Creates and returns a text checking result with the specified dash corrected replacement string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func dashCheckingResult(range: NSRange, replacementString: String) -> NSTextCheckingResult
```

## Parameters

- `range`: The range of the detected result.
- `replacementString`: The replacement string.

## Return Value

Returns an `NSTextCheckingResult` with the specified [`range`](range.md) and a [`resultType`](resulttype.md) of [`dash`](checkingtype/dash.md).

## See Also

### Text Checking Results for Typography

- [`quoteCheckingResult(range:replacementString:)`](quotecheckingresult(range_replacementstring_)~7580dd.md) — Creates and returns a text checking result with the specified quote-balanced replacement string.
