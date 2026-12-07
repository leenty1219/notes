---
title: "remove(from:forMode:)"
path: /documentation/foundation/netservice/remove(from:formode:)
url: https://developer.apple.com/documentation/foundation/netservice/remove(from:formode:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# remove(from:forMode:)

*Instance Method*

Removes the service from the given run loop for a given mode.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
func remove(from aRunLoop: RunLoop, forMode mode: RunLoop.Mode)
```

## Parameters

- `aRunLoop`: The run loop from which to remove the receiver.
- `mode`: The run loop mode from which to remove the receiver. Possible values for `mode` are discussed in the “Constants” section of [`RunLoop`](../runloop.md).

## Discussion

You can use this method in conjunction with [`schedule(in:forMode:)`](schedule(in_formode_)~49b145.md) to transfer the service to a different run loop. Although it is possible to remove an `NSNetService` object completely from any run loop and then attempt actions on it, it is an error to do so.

## See Also

### Managing Run Loops

- [`schedule(in:forMode:)`](schedule(in_formode_)~49b145.md) — Adds the service to the specified run loop. *(deprecated)*
