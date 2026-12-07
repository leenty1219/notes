---
title: "write(to:atomically:)"
path: /documentation/foundation/nsarray/write(to:atomically:)
url: https://developer.apple.com/documentation/foundation/nsarray/write(to:atomically:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# write(to:atomically:)

*Instance Method*

Writes the contents of the array to the location specified by a given URL.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
func write(to url: URL, atomically: Bool) -> Bool
```

## Parameters

- `url`: The location at which to write the array.
- `atomically`: If [`true`](../../swift/true.md), the array is written to an auxiliary location, and then the auxiliary location is renamed to `aURL`. If [`false`](../../swift/false.md), the array is written directly to `aURL`. The [`true`](../../swift/true.md) option guarantees that `aURL`, if it exists at all, won’t be corrupted even if the system should crash during writing.

## Return Value

[`true`](../../swift/true.md) if the location is written successfully, otherwise [`false`](../../swift/false.md).

## Discussion

If the array’s contents are all property list objects (`NSString`, `NSData`, `NSArray`, or `NSDictionary` objects), the location written by this method can be used to initialize a new array with the class method `NSArray/init(contentsOfURL:)-fk8x` or the instance method `NSArray/init(contentsOfURL:)-5lo2y`.

## See Also

### Storing Arrays

- [`write(toFile:atomically:)`](write(tofile_atomically_)~b6f42a.md) — Writes the contents of the array to a file at a given path. *(deprecated)*
