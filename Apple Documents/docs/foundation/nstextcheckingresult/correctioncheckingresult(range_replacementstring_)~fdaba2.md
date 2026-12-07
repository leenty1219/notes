---
title: "correctionCheckingResult(range:replacementString:)"
path: /documentation/foundation/nstextcheckingresult/correctioncheckingresult(range:replacementstring:)
url: https://developer.apple.com/documentation/foundation/nstextcheckingresult/correctioncheckingresult(range:replacementstring:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# correctionCheckingResult(range:replacementString:)

*Type Method*

Creates and returns a text checking result after detecting a possible correction.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func correctionCheckingResult(range: NSRange, replacementString: String) -> NSTextCheckingResult
```

## Parameters

- `range`: The range of the detected result.
- `replacementString`: The suggested replacement string.

## Return Value

Returns an `NSTextCheckingResult` with the specified [`range`](range.md) and a [`resultType`](resulttype.md) of [`spelling`](checkingtype/spelling.md).

## See Also

### Related Documentation

- [`replacementString`](replacementstring.md) — A replacement string from one of a number of replacement checking results.

### Text Checking Results for Spelling

- [`spellCheckingResult(range:)`](spellcheckingresult(range_)~7d3138.md) — Creates and returns a text checking result with the range of a misspelled word.
