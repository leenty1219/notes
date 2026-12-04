---
title: "length"
path: /documentation/foundation/nsstring/length
url: https://developer.apple.com/documentation/foundation/nsstring/length
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# length

*Instance Property*

The number of UTF-16 code units in the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var length: Int { get }
```

## Discussion

This number includes the individual characters of composed character sequences, so you cannot use this property to determine if a string will be visible when printed or how long it will appear.

## See Also

### Related Documentation

- [`size(withAttributes:)`](size(withattributes_)~6b8fe8.md) — Returns the bounding box size the receiver occupies when drawn with the given attributes.

### Getting a String’s Length

- [`lengthOfBytes(using:)`](lengthofbytes(using_)~fc7762.md) — Returns the number of bytes required to store the receiver in a given encoding.
- [`maximumLengthOfBytes(using:)`](maximumlengthofbytes(using_)~edb80a.md) — Returns the maximum number of bytes needed to store the receiver in a given encoding.
