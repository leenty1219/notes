---
title: "schedule(in:forMode:)"
path: /documentation/foundation/netservice/schedule(in:formode:)
url: https://developer.apple.com/documentation/foundation/netservice/schedule(in:formode:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# schedule(in:forMode:)

*Instance Method*

Adds the service to the specified run loop.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
func schedule(in aRunLoop: RunLoop, forMode mode: RunLoop.Mode)
```

## Parameters

- `aRunLoop`: The run loop to which to add the receiver.
- `mode`: The run loop mode to which to add the receiver. Possible values for `mode` are discussed in the “Constants” section of [`RunLoop`](../runloop.md).

## Discussion

You can use this method in conjunction with [`remove(from:forMode:)`](remove(from_formode_)~0223a3.md) to transfer a service to a different run loop. You should not attempt to run a service on multiple run loops.

## See Also

### Managing Run Loops

- [`remove(from:forMode:)`](remove(from_formode_)~0223a3.md) — Removes the service from the given run loop for a given mode. *(deprecated)*
