---
title: "NSRange"
path: /documentation/foundation/nsrange-c.struct
url: https://developer.apple.com/documentation/foundation/nsrange-c.struct
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSRange

*Structure*

A structure used to describe a portion of a series, such as characters in a string or objects in an array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
typedef struct _NSRange { ... } NSRange;
```

## Discussion

Foundation functions that operate on ranges include the following:

- [`NSEqualRanges(_:_:)`](nsequalranges(____)~0ae4e6.md)
- [`NSIntersectionRange(_:_:)`](nsintersectionrange(____)~de624b.md)
- [`NSLocationInRange(_:_:)`](nslocationinrange(____)~e5db5c.md)
- [`NSMakeRange(_:_:)`](nsmakerange(____)~9b651d.md)
- [`NSMaxRange(_:)`](nsmaxrange(__)~db5d94.md)
- [`NSRangeFromString(_:)`](nsrangefromstring(__)~ec5745.md)
- [`NSStringFromRange(_:)`](nsstringfromrange(__)~a9f158.md)
- [`NSUnionRange(_:_:)`](nsunionrange(____)~5451ab.md)

## Topics

### Managing ranges

- [`NSEqualRanges(_:_:)`](nsequalranges(____)~0ae4e6.md) — Returns a Boolean value that indicates whether two given ranges are equal.
- [`NSIntersectionRange(_:_:)`](nsintersectionrange(____)~de624b.md) — Returns the intersection of the specified ranges.
- [`NSLocationInRange(_:_:)`](nslocationinrange(____)~e5db5c.md) — Returns a Boolean value that indicates whether a specified position is in a given range.
- [`NSMakeRange(_:_:)`](nsmakerange(____)~9b651d.md) — Creates a new NSRange from the specified values.
- [`NSMaxRange(_:)`](nsmaxrange(__)~db5d94.md) — Returns the sum of the location and length of the range.
- [`NSRangeFromString(_:)`](nsrangefromstring(__)~ec5745.md) — Returns a range from a textual representation.
- [`NSStringFromRange(_:)`](nsstringfromrange(__)~a9f158.md) — Returns a string representation of a range.
- [`NSUnionRange(_:_:)`](nsunionrange(____)~5451ab.md) — Returns the union of the specified ranges.

### Related types

- [`NSRangePointer`](nsrangepointer.md) — Type indicating a parameter is a pointer to an `NSRange` structure.
- [`NSNotFound`](nsnotfound-4qp9h.md) — A value indicating that a requested item couldn’t be found or doesn’t exist.

### Instance Properties

- [`length`](nsrange-c.struct/length.md)
- [`location`](nsrange-c.struct/location.md)
