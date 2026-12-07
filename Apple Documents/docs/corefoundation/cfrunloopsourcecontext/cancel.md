---
title: "cancel"
path: /documentation/corefoundation/cfrunloopsourcecontext/cancel
url: https://developer.apple.com/documentation/corefoundation/cfrunloopsourcecontext/cancel
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# cancel

*Instance Property*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var cancel: ((UnsafeMutableRawPointer?, CFRunLoop?, CFRunLoopMode?) -> Void)!
```

## Parameters

- `info`: The `info` member of the [`CFRunLoopSourceContext`](../cfrunloopsourcecontext.md) structure that was used when creating the run loop source.
- `rl`: The run loop from which the run loop source is being removed.
- `mode`: The run loop mode from which the run loop source is being removed.

## Discussion

A cancel callback for the run loop source. This callback is called when the source is removed from a run loop mode. Can be `NULL`.

## See Also

### Callbacks

- [`equal`](equal.md) — An equality test callback for your program-defined `info` pointer. Can be `NULL`.
- [`hash`](hash.md) — A hash calculation callback for your program-defined `info` pointer. Can be `NULL`.
- [`perform`](perform.md) — A perform callback for the run loop source. This callback is called when the source has fired.
- [`schedule`](schedule.md) — A scheduling callback for the run loop source. This callback is called when the source is added to a run loop mode. Can be `NULL`.
