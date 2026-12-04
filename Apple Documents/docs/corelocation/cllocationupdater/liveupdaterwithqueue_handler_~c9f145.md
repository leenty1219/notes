---
title: "liveUpdaterWithQueue:handler:"
path: /documentation/corelocation/cllocationupdater/liveupdaterwithqueue:handler:
url: https://developer.apple.com/documentation/corelocation/cllocationupdater/liveupdaterwithqueue:handler:
kind: method
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# liveUpdaterWithQueue:handler:

*Type Method*

Creates a location updater on the queue you specify.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
+ (instancetype) liveUpdaterWithQueue:(dispatch_queue_t) queue handler:(void (^)(CLUpdate *update)) handler;
```

## Parameters

- `queue`: Specifies the queue to which the framework submits the handler with each available update
- `handler`: The block that the framework invokes with each update.

## Return Value

Returns a location updater instance with the specified queue and update handler.

## See Also

### Creating a location updater

- [`liveUpdaterWithConfiguration:queue:handler:`](liveupdaterwithconfiguration_queue_handler_~a8fccf.md) — Creates a location updater with the configuration and queue that you specify.
- [`CLLiveUpdateConfiguration`](../clliveupdateconfiguration.md) — Specifies the types of locations that a location updater generates.
