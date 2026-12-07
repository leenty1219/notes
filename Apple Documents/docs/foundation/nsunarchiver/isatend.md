---
title: "isAtEnd"
path: /documentation/foundation/nsunarchiver/isatend
url: https://developer.apple.com/documentation/foundation/nsunarchiver/isatend
kind: property
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# isAtEnd

*Instance Property*

A Boolean value that indicates whether the receiver has reached the end of the encoded data while decoding.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```swift
var isAtEnd: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if the receiver has reached the end of the encoded data while decoding, otherwise [`false`](../../swift/false.md).

You can invoke this method after invoking `decodeObject` to discover whether the archive contains extra data following the encoded object graph. If it does, you can either ignore this anomaly or consider it an error.

## See Also

### Managing an NSUnarchiver

- [`systemVersion`](systemversion-swift.property.md) — The system version number in effect when the archive was created. *(deprecated)*
