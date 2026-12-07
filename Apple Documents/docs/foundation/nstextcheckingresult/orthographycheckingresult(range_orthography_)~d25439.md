---
title: "orthographyCheckingResult(range:orthography:)"
path: /documentation/foundation/nstextcheckingresult/orthographycheckingresult(range:orthography:)
url: https://developer.apple.com/documentation/foundation/nstextcheckingresult/orthographycheckingresult(range:orthography:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# orthographyCheckingResult(range:orthography:)

*Type Method*

Creates and returns a text checking result with the specified orthography.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func orthographyCheckingResult(range: NSRange, orthography: NSOrthography) -> NSTextCheckingResult
```

## Parameters

- `range`: The range of the detected result.
- `orthography`: An orthography object that describes the script.

## Return Value

Returns an `NSTextCheckingResult` with the specified [`range`](range.md) and a [`resultType`](resulttype.md) of [`orthography`](checkingtype/orthography.md).

## See Also

### Text Checking Results for Orthography

- [`orthography`](orthography.md) — The detected orthography of a type checking result.
