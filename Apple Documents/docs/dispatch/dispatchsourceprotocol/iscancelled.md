---
title: "isCancelled"
path: /documentation/dispatch/dispatchsourceprotocol/iscancelled
url: https://developer.apple.com/documentation/dispatch/dispatchsourceprotocol/iscancelled
kind: property
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# isCancelled

*Instance Property*

Returns a Boolean indicating whether the given dispatch source has been canceled.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var isCancelled: Bool { get }
```

## See Also

### Canceling a Dispatch Source

- [`cancel()`](cancel().md) — Asynchronously cancels the dispatch source, preventing any further invocation of its event handler block.
- [`setCancelHandler(handler:)`](setcancelhandler(handler_)~af0643.md) — Sets the cancellation handler block for the dispatch source.
- [`setCancelHandler(qos:flags:handler:)`](setcancelhandler(qos_flags_handler_)~1c559a.md) — Sets the cancellation handler block for the dispatch source with the specified quality-of-service class and work item options.
