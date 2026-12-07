---
title: "init(forWritingWith:)"
path: /documentation/foundation/nsarchiver/init(forwritingwith:)
url: https://developer.apple.com/documentation/foundation/nsarchiver/init(forwritingwith:)
kind: init
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# init(forWritingWith:)

*Initializer*

Returns an archiver, initialized to encode stream and version information into a given mutable data object.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```swift
init(forWritingWith mdata: NSMutableData)
```

## Parameters

- `mdata`: The mutable data object into which to write the archive. This value must not be `nil`.

## Return Value

An archiver object, initialized to encode stream and version information into `data`.

## Discussion

Raises an `NSInvalidArgumentException` if `data` is `nil`.

## See Also

### Related Documentation

- [`archiverData`](archiverdata.md) — The receiver’s archive data. *(deprecated)*
- [Archives and Serializations Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Archiving/Archiving.html#//apple_ref/doc/uid/10000047i)
