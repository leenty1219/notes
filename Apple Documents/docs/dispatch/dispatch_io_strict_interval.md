---
title: "DISPATCH_IO_STRICT_INTERVAL"
path: /documentation/dispatch/dispatch_io_strict_interval
url: https://developer.apple.com/documentation/dispatch/dispatch_io_strict_interval
kind: var
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DISPATCH_IO_STRICT_INTERVAL

*Global Variable*

Enqueue handlers for a channel at strict intervals regardless of how much data has been read or written.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var DISPATCH_IO_STRICT_INTERVAL: Int32 { get }
```

## Discussion

Setting this flag can lead to the handler being called even if the amount of data does not exceed the channel’s low-water mark.

## See Also

### Interval Flags

- [`strictInterval`](dispatchio/intervalflags/strictinterval.md) — Enqueue handlers for a channel at strict intervals regardless of how much data has been read or written.
