---
title: "strictInterval"
path: /documentation/dispatch/dispatchio/intervalflags/strictinterval
url: https://developer.apple.com/documentation/dispatch/dispatchio/intervalflags/strictinterval
kind: property
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# strictInterval

*Type Property*

Enqueue handlers for a channel at strict intervals regardless of how much data has been read or written.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static let strictInterval: DispatchIO.IntervalFlags
```

## Discussion

Setting this flag can lead to the handler being called even if the amount of data does not exceed the channel’s low-water mark.

## See Also

### Interval Flags

- [`DISPATCH_IO_STRICT_INTERVAL`](../../dispatch_io_strict_interval.md) — Enqueue handlers for a channel at strict intervals regardless of how much data has been read or written.
