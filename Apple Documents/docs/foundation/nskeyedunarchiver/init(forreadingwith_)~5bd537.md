---
title: "init(forReadingWith:)"
path: /documentation/foundation/nskeyedunarchiver/init(forreadingwith:)
url: https://developer.apple.com/documentation/foundation/nskeyedunarchiver/init(forreadingwith:)
kind: init
module: Foundation
platforms: "iOS 2.0+ (deprecated 12.0), iPadOS 2.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.14), tvOS 9.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 5.0)"
---

# init(forReadingWith:)

*Initializer*

Initializes an archiver to decode data from the specified location.

**Availability:** iOS 2.0+ (deprecated 12.0), iPadOS 2.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.14), tvOS 9.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 5.0)

```swift
init(forReadingWith data: Data)
```

## Parameters

- `data`: An archive previously encoded by [`NSKeyedArchiver`](../nskeyedarchiver.md).

## Return Value

An [`NSKeyedUnarchiver`](../nskeyedunarchiver.md) object initialized for for decoding `data`.

## Discussion

When you finish decoding data, you should invoke [`finishDecoding()`](finishdecoding().md).

This method throws an exception if `data` is not a valid archive.

## See Also

### Related Documentation

- [Archives and Serializations Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Archiving/Archiving.html#//apple_ref/doc/uid/10000047i)

### Creating a Keyed Unarchiver

- [`init(forReadingFrom:)`](init(forreadingfrom_)~5d234e.md) — Initializes an archiver to decode data from the specified location.
- [`init()`](init().md) — Initializes an archiver to decode data. *(deprecated)*
