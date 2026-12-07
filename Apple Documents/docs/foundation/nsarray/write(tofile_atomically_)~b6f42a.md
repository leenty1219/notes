---
title: "write(toFile:atomically:)"
path: /documentation/foundation/nsarray/write(tofile:atomically:)
url: https://developer.apple.com/documentation/foundation/nsarray/write(tofile:atomically:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# write(toFile:atomically:)

*Instance Method*

Writes the contents of the array to a file at a given path.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
func write(toFile path: String, atomically useAuxiliaryFile: Bool) -> Bool
```

## Parameters

- `path`: The path at which to write the contents of the array.

  If `path` contains a tilde (~) character, you must expand it with [`expandingTildeInPath`](../nsstring/expandingtildeinpath.md) before invoking this method.
- `useAuxiliaryFile`: If [`true`](../../swift/true.md), the array is written to an auxiliary file, and then the auxiliary file is renamed to `path`. If [`false`](../../swift/false.md), the array is written directly to `path`. The [`true`](../../swift/true.md) option guarantees that `path`, if it exists at all, won’t be corrupted even if the system should crash during writing.

## Return Value

[`true`](../../swift/true.md) if the file is written successfully, otherwise [`false`](../../swift/false.md).

## Discussion

If the array’s contents are all property list objects (`NSString`, `NSData`, `NSArray`, or `NSDictionary` objects), the file written by this method can be used to initialize a new array with the class method [`arrayWithContentsOfFile:`](arraywithcontentsoffile_~dc643e.md) or the instance method [`init(contentsOfFile:)`](init(contentsoffile_)~e5815b.md). This method recursively validates that all the contained objects are property list objects before writing out the file, and returns [`false`](../../swift/false.md) if all the objects are not property list objects, since the resultant file would not be a valid property list.

## See Also

### Related Documentation

- [`init(contentsOfFile:)`](init(contentsoffile_)~e5815b.md) — Initializes a newly allocated array with the contents of the file specified by a given path. *(deprecated)*

### Storing Arrays

- [`write(to:atomically:)`](write(to_atomically_)~8021e2.md) — Writes the contents of the array to the location specified by a given URL. *(deprecated)*
