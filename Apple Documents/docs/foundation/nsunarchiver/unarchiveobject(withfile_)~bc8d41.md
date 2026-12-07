---
title: "unarchiveObject(withFile:)"
path: /documentation/foundation/nsunarchiver/unarchiveobject(withfile:)
url: https://developer.apple.com/documentation/foundation/nsunarchiver/unarchiveobject(withfile:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# unarchiveObject(withFile:)

*Type Method*

Decodes and returns the object archived in the file `path`.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```swift
class func unarchiveObject(withFile path: String) -> Any?
```

## Parameters

- `path`: The path to a file than contains an archive created using [`NSArchiver`](../nsarchiver.md).

## Return Value

The object, or object graph, that was archived in the file at `path`. Returns `nil` if the file at `path` cannot be unarchived.

## Discussion

This convenience method reads the file by invoking the `NSData` method [`dataWithContentsOfFile:`](../nsdata/datawithcontentsoffile_~db9965.md) and then invokes [`unarchiveObject(with:)`](unarchiveobject(with_)~18cc91.md).

## See Also

### Decoding objects

- [`unarchiveObject(with:)`](unarchiveobject(with_)~18cc91.md) — Decodes and returns the object archived in a given `NSData` object. *(deprecated)*
