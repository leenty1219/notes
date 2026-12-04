---
title: "NSRangeFromString(_:)"
path: /documentation/foundation/nsrangefromstring(_:)
url: https://developer.apple.com/documentation/foundation/nsrangefromstring(_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSRangeFromString(_:)

*Function*

Returns a range from a textual representation.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSRangeFromString(_ aString: String) -> NSRange
```

## Discussion

Scans `aString` for two integers which are used as the location and length values, in that order, to create an `NSRange` struct. If `aString` only contains a single integer, it is used as the location value. If `aString` does not contain any integers, this function returns an `NSRange` struct whose location and length values are both 0.

## See Also

### Managing ranges

- [`NSEqualRanges(_:_:)`](nsequalranges(____)~0ae4e6.md) — Returns a Boolean value that indicates whether two given ranges are equal.
- [`NSIntersectionRange(_:_:)`](nsintersectionrange(____)~de624b.md) — Returns the intersection of the specified ranges.
- [`NSLocationInRange(_:_:)`](nslocationinrange(____)~e5db5c.md) — Returns a Boolean value that indicates whether a specified position is in a given range.
- [`NSMakeRange(_:_:)`](nsmakerange(____)~9b651d.md) — Creates a new NSRange from the specified values.
- [`NSMaxRange(_:)`](nsmaxrange(__)~db5d94.md) — Returns the sum of the location and length of the range.
- [`NSStringFromRange(_:)`](nsstringfromrange(__)~a9f158.md) — Returns a string representation of a range.
- [`NSUnionRange(_:_:)`](nsunionrange(____)~5451ab.md) — Returns the union of the specified ranges.
