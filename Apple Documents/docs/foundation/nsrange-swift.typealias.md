---
title: "NSRange"
path: /documentation/foundation/nsrange-swift.typealias
url: https://developer.apple.com/documentation/foundation/nsrange-swift.typealias
kind: typealias
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSRange

*Type Alias*

A structure used to describe a portion of a series, such as characters in a string or objects in an array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
typealias NSRange = _NSRange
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

### Creating a range

- [`init()`](nsrange-swift.typealias/init().md) — Creates an empty range.
- [`init(location:length:)`](nsrange-swift.typealias/init(location_length_)~4f6824.md) — Creates a range with the given location and length.

### Accessing range properties

- [`location`](nsrange-swift.typealias/location.md) — The index of the first member of the range.
- [`length`](nsrange-swift.typealias/length.md) — The number of items in the range.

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

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
