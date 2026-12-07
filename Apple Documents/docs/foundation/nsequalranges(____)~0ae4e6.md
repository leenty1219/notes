---
title: "NSEqualRanges(_:_:)"
path: /documentation/foundation/nsequalranges(_:_:)
url: https://developer.apple.com/documentation/foundation/nsequalranges(_:_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSEqualRanges(_:_:)

*Function*

Returns a Boolean value that indicates whether two given ranges are equal.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSEqualRanges(_ range1: NSRange, _ range2: NSRange) -> Bool
```

## Return Value

[`true`](../swift/true.md) if `range1` and `range2` have the same locations and lengths.

## See Also

### Managing ranges

- [`NSIntersectionRange(_:_:)`](nsintersectionrange(____)~de624b.md) — Returns the intersection of the specified ranges.
- [`NSLocationInRange(_:_:)`](nslocationinrange(____)~e5db5c.md) — Returns a Boolean value that indicates whether a specified position is in a given range.
- [`NSMakeRange(_:_:)`](nsmakerange(____)~9b651d.md) — Creates a new NSRange from the specified values.
- [`NSMaxRange(_:)`](nsmaxrange(__)~db5d94.md) — Returns the sum of the location and length of the range.
- [`NSRangeFromString(_:)`](nsrangefromstring(__)~ec5745.md) — Returns a range from a textual representation.
- [`NSStringFromRange(_:)`](nsstringfromrange(__)~a9f158.md) — Returns a string representation of a range.
- [`NSUnionRange(_:_:)`](nsunionrange(____)~5451ab.md) — Returns the union of the specified ranges.
