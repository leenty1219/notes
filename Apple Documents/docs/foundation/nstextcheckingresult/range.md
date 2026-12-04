---
title: "range"
path: /documentation/foundation/nstextcheckingresult/range
url: https://developer.apple.com/documentation/foundation/nstextcheckingresult/range
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# range

*Instance Property*

Returns the range of the result that the receiver represents.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var range: NSRange { get }
```

## Discussion

This property will be present for all returned `NSTextCheckingResult` instances.

## See Also

### Text Checking Type Range and Type

- [`resultType`](resulttype.md) — Returns the text checking result type that the receiver represents.
- [`numberOfRanges`](numberofranges.md) — Returns the number of ranges.
- [`range(at:)`](range(at_)~b3a308.md) — Returns the result type that the range represents.
