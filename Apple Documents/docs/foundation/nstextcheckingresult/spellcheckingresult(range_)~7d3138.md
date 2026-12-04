---
title: "spellCheckingResult(range:)"
path: /documentation/foundation/nstextcheckingresult/spellcheckingresult(range:)
url: https://developer.apple.com/documentation/foundation/nstextcheckingresult/spellcheckingresult(range:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# spellCheckingResult(range:)

*Type Method*

Creates and returns a text checking result with the range of a misspelled word.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func spellCheckingResult(range: NSRange) -> NSTextCheckingResult
```

## Parameters

- `range`: The range of the detected result.

## Return Value

Returns an `NSTextCheckingResult` with the specified [`range`](range.md) and a [`resultType`](resulttype.md) of [`spelling`](checkingtype/spelling.md).

## See Also

### Text Checking Results for Spelling

- [`correctionCheckingResult(range:replacementString:)`](correctioncheckingresult(range_replacementstring_)~fdaba2.md) — Creates and returns a text checking result after detecting a possible correction.
