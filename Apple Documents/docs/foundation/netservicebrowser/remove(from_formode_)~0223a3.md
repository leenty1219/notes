---
title: "remove(from:forMode:)"
path: /documentation/foundation/netservicebrowser/remove(from:formode:)
url: https://developer.apple.com/documentation/foundation/netservicebrowser/remove(from:formode:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# remove(from:forMode:)

*Instance Method*

Removes the receiver from the specified run loop.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
func remove(from aRunLoop: RunLoop, forMode mode: RunLoop.Mode)
```

## Parameters

- `aRunLoop`: Run loop from which to remove the receiver.
- `mode`: Run loop mode in which to perform this operation, such as [`default`](../runloop/mode/default.md). See the Run Loop Modes section of the [`RunLoop`](../runloop.md) class for other run loop mode values.

## Discussion

You can use this method in conjunction with [`schedule(in:forMode:)`](schedule(in_formode_)~49b145.md) to transfer the receiver to a run loop other than the default one. Although it is possible to remove an `NSNetService` object completely from any run loop and then attempt actions on it, you must not do it.

## See Also

### Managing Run Loops

- [`schedule(in:forMode:)`](schedule(in_formode_)~49b145.md) — Adds the receiver to the specified run loop. *(deprecated)*
