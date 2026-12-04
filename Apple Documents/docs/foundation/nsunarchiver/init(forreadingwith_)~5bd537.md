---
title: "init(forReadingWith:)"
path: /documentation/foundation/nsunarchiver/init(forreadingwith:)
url: https://developer.apple.com/documentation/foundation/nsunarchiver/init(forreadingwith:)
kind: init
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# init(forReadingWith:)

*Initializer*

Returns an `NSUnarchiver` object initialized to read an archive from a given data object.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```swift
init?(forReadingWith data: Data)
```

## Parameters

- `data`: The archive data.

## Return Value

An `NSUnarchiver` object initialized to read an archive from `data`. Returns `nil` if `data` is not a valid archive.

## Discussion

The method decodes the system version number that was archived in `data` prepares the `NSUnarchiver` object for a subsequent invocation of [`decodeObject()`](../nscoder/decodeobject().md).

Raises an `NSInvalidArgumentException` if `data` is `nil`.

## See Also

### Related Documentation

- [Archives and Serializations Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Archiving/Archiving.html#//apple_ref/doc/uid/10000047i)
- [`systemVersion`](systemversion-swift.property.md) — The system version number in effect when the archive was created. *(deprecated)*
