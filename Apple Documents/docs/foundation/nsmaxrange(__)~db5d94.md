---
title: "NSMaxRange(_:)"
path: /documentation/foundation/nsmaxrange(_:)
url: https://developer.apple.com/documentation/foundation/nsmaxrange(_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMaxRange(_:)

*Function*

Returns the sum of the location and length of the range.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSMaxRange(_ range: NSRange) -> Int
```

## Return Value

The sum of the location and length of the range—that is, `range.location` + `range.length`.

## See Also

### Managing ranges

- [`NSEqualRanges(_:_:)`](nsequalranges(____)~0ae4e6.md) — Returns a Boolean value that indicates whether two given ranges are equal.
- [`NSIntersectionRange(_:_:)`](nsintersectionrange(____)~de624b.md) — Returns the intersection of the specified ranges.
- [`NSLocationInRange(_:_:)`](nslocationinrange(____)~e5db5c.md) — Returns a Boolean value that indicates whether a specified position is in a given range.
- [`NSMakeRange(_:_:)`](nsmakerange(____)~9b651d.md) — Creates a new NSRange from the specified values.
- [`NSRangeFromString(_:)`](nsrangefromstring(__)~ec5745.md) — Returns a range from a textual representation.
- [`NSStringFromRange(_:)`](nsstringfromrange(__)~a9f158.md) — Returns a string representation of a range.
- [`NSUnionRange(_:_:)`](nsunionrange(____)~5451ab.md) — Returns the union of the specified ranges.
