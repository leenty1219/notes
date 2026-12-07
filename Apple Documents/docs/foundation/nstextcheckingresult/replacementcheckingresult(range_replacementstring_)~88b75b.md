---
title: "replacementCheckingResult(range:replacementString:)"
path: /documentation/foundation/nstextcheckingresult/replacementcheckingresult(range:replacementstring:)
url: https://developer.apple.com/documentation/foundation/nstextcheckingresult/replacementcheckingresult(range:replacementstring:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# replacementCheckingResult(range:replacementString:)

*Type Method*

Creates and returns a text checking result with the specified replacement string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func replacementCheckingResult(range: NSRange, replacementString: String) -> NSTextCheckingResult
```

## Parameters

- `range`: The range of the detected result.
- `replacementString`: The replacement string.

## Return Value

Returns an `NSTextCheckingResult` with the specified [`range`](range.md) and a [`resultType`](resulttype.md) of [`replacement`](checkingtype/replacement.md).

## See Also

### Text Checking Results for Text Replacement

- [`replacementString`](replacementstring.md) — A replacement string from one of a number of replacement checking results.
