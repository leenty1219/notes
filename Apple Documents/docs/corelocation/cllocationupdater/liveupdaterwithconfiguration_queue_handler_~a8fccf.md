---
title: "liveUpdaterWithConfiguration:queue:handler:"
path: /documentation/corelocation/cllocationupdater/liveupdaterwithconfiguration:queue:handler:
url: https://developer.apple.com/documentation/corelocation/cllocationupdater/liveupdaterwithconfiguration:queue:handler:
kind: method
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# liveUpdaterWithConfiguration:queue:handler:

*Type Method*

Creates a location updater with the configuration and queue that you specify.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
+ (instancetype) liveUpdaterWithConfiguration:(CLLiveUpdateConfiguration) configuration queue:(dispatch_queue_t) queue handler:(void (^)(CLUpdate *update)) handler;
```

## Parameters

- `configuration`: Specifies the live update configuration that the framework uses.
- `queue`: Specifies the queue to which the framework submits the handler with each available update.
- `handler`: The block that the framework invokes with each update.

## Return Value

Returns a location updater instance with the specified configuration, queue, and update handler.

## See Also

### Creating a location updater

- [`liveUpdaterWithQueue:handler:`](liveupdaterwithqueue_handler_~c9f145.md) — Creates a location updater on the queue you specify.
- [`CLLiveUpdateConfiguration`](../clliveupdateconfiguration.md) — Specifies the types of locations that a location updater generates.
