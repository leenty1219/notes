---
title: "linkCheckingResult(range:url:)"
path: /documentation/foundation/nstextcheckingresult/linkcheckingresult(range:url:)
url: https://developer.apple.com/documentation/foundation/nstextcheckingresult/linkcheckingresult(range:url:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# linkCheckingResult(range:url:)

*Type Method*

Creates and returns a text checking result with the specified URL.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func linkCheckingResult(range: NSRange, url: URL) -> NSTextCheckingResult
```

## Parameters

- `range`: The range of the detected result.
- `url`: The URL.

## Return Value

Returns an `NSTextCheckingResult` with the specified [`range`](range.md) and a [`resultType`](resulttype.md) of [`link`](checkingtype/link.md).

## See Also

### Text Checking Results for URLs

- [`url`](url.md) — The URL of a type checking result.
