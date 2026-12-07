---
title: "schedule(in:forMode:)"
path: /documentation/foundation/netservicebrowser/schedule(in:formode:)
url: https://developer.apple.com/documentation/foundation/netservicebrowser/schedule(in:formode:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# schedule(in:forMode:)

*Instance Method*

Adds the receiver to the specified run loop.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
func schedule(in aRunLoop: RunLoop, forMode mode: RunLoop.Mode)
```

## Parameters

- `aRunLoop`: Run loop in which to schedule the receiver.
- `mode`: Run loop mode in which to perform this operation, such as [`default`](../runloop/mode/default.md). See the Run Loop Modes section of the [`RunLoop`](../runloop.md) class for other run loop mode values.

## Discussion

You can use this method in conjunction with [`remove(from:forMode:)`](remove(from_formode_)~0223a3.md) to transfer the receiver to a run loop other than the default one. You should not attempt to run the receiver on multiple run loops.

## See Also

### Managing Run Loops

- [`remove(from:forMode:)`](remove(from_formode_)~0223a3.md) — Removes the receiver from the specified run loop. *(deprecated)*
