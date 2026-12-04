---
title: "schedule"
path: /documentation/corefoundation/cfrunloopsourcecontext/schedule
url: https://developer.apple.com/documentation/corefoundation/cfrunloopsourcecontext/schedule
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# schedule

*Instance Property*

A scheduling callback for the run loop source. This callback is called when the source is added to a run loop mode. Can be `NULL`.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var schedule: ((UnsafeMutableRawPointer?, CFRunLoop?, CFRunLoopMode?) -> Void)!
```

## Parameters

- `info`: The `info` member of the [`CFRunLoopSourceContext`](../cfrunloopsourcecontext.md) structure that was used when creating the run loop source.
- `rl`: The run loop in which the source is being scheduled.
- `mode`: The run loop mode in which the source is being scheduled.

## See Also

### Callbacks

- [`cancel`](cancel.md)
- [`equal`](equal.md) — An equality test callback for your program-defined `info` pointer. Can be `NULL`.
- [`hash`](hash.md) — A hash calculation callback for your program-defined `info` pointer. Can be `NULL`.
- [`perform`](perform.md) — A perform callback for the run loop source. This callback is called when the source has fired.
