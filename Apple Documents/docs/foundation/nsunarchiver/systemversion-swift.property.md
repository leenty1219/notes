---
title: "systemVersion"
path: /documentation/foundation/nsunarchiver/systemversion-swift.property
url: https://developer.apple.com/documentation/foundation/nsunarchiver/systemversion-swift.property
kind: property
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# systemVersion

*Instance Property*

The system version number in effect when the archive was created.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```swift
var systemVersion: UInt32 { get }
```

## Discussion

This information is available as soon as the receiver has been initialized.

## See Also

### Managing an NSUnarchiver

- [`isAtEnd`](isatend.md) — A Boolean value that indicates whether the receiver has reached the end of the encoded data while decoding. *(deprecated)*
