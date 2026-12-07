---
title: "reservedSpaceLength"
path: /documentation/foundation/port/reservedspacelength
url: https://developer.apple.com/documentation/foundation/port/reservedspacelength
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# reservedSpaceLength

*Instance Property*

The number of bytes of space reserved by the receiver for sending data.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var reservedSpaceLength: Int { get }
```

## Discussion

The number of bytes reserved by the receiver for sending data. The default length is `0`.

## See Also

### Setting information

- [`send(before:components:from:reserved:)`](send(before_components_from_reserved_)~1215d4.md) — This method is provided for subclasses that have custom types of `NSPort`.
- [`send(before:msgid:components:from:reserved:)`](send(before_msgid_components_from_reserved_)~9da77a.md) — This method is provided for subclasses that have custom types of `NSPort`.
