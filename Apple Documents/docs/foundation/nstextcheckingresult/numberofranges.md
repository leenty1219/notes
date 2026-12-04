---
title: "numberOfRanges"
path: /documentation/foundation/nstextcheckingresult/numberofranges
url: https://developer.apple.com/documentation/foundation/nstextcheckingresult/numberofranges
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# numberOfRanges

*Instance Property*

Returns the number of ranges.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var numberOfRanges: Int { get }
```

## Discussion

A result must have at least one range, but may optionally have more (for example, to represent regular expression capture groups).

Passing [`range(at:)`](range(at_)~b3a308.md) the value `0` always returns the value of the the [`range`](range.md) property.  Additional ranges, if any, will have indexes from `1` to `numberOfRanges``-1`.

## See Also

### Text Checking Type Range and Type

- [`range`](range.md) — Returns the range of the result that the receiver represents.
- [`resultType`](resulttype.md) — Returns the text checking result type that the receiver represents.
- [`range(at:)`](range(at_)~b3a308.md) — Returns the result type that the range represents.
