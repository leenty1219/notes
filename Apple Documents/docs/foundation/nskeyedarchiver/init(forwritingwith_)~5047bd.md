---
title: "init(forWritingWith:)"
path: /documentation/foundation/nskeyedarchiver/init(forwritingwith:)
url: https://developer.apple.com/documentation/foundation/nskeyedarchiver/init(forwritingwith:)
kind: init
module: Foundation
platforms: "iOS 2.0+ (deprecated 12.0), iPadOS 2.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.14), tvOS 9.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 5.0)"
---

# init(forWritingWith:)

*Initializer*

Initializes an archiver to encode data into a given a mutable-data object.

**Availability:** iOS 2.0+ (deprecated 12.0), iPadOS 2.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.14), tvOS 9.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 5.0)

```swift
init(forWritingWith data: NSMutableData)
```

## Parameters

- `data`: The mutable-data object into which the archive is written.

## Discussion

When you finish encoding data, you must invoke [`finishEncoding()`](finishencoding().md) at which point `data` is filled. The format of the receiver is `NSPropertyListBinaryFormat_v1_0`.

## See Also

### Related Documentation

- [Archives and Serializations Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Archiving/Archiving.html#//apple_ref/doc/uid/10000047i)

### Creating a Keyed Archiver

- [`init(requiringSecureCoding:)`](init(requiringsecurecoding_)~78acb9.md) — Creates an archiver to encode data, and optionally disables secure coding.
- [`init()`](init().md) — Initializes an archiver to encode data. *(deprecated)*
