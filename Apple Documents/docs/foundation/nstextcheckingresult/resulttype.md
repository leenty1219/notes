---
title: "resultType"
path: /documentation/foundation/nstextcheckingresult/resulttype
url: https://developer.apple.com/documentation/foundation/nstextcheckingresult/resulttype
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# resultType

*Instance Property*

Returns the text checking result type that the receiver represents.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var resultType: NSTextCheckingResult.CheckingType { get }
```

## Discussion

The possible result types for the built in checking capabilities are described in [`NSTextCheckingResult.CheckingType`](checkingtype.md).

This property will be present for all returned `NSTextCheckingResult` instances.

## See Also

### Text Checking Type Range and Type

- [`range`](range.md) — Returns the range of the result that the receiver represents.
- [`numberOfRanges`](numberofranges.md) — Returns the number of ranges.
- [`range(at:)`](range(at_)~b3a308.md) — Returns the result type that the range represents.
