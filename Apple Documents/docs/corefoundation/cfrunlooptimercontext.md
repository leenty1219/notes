---
title: "CFRunLoopTimerContext"
path: /documentation/corefoundation/cfrunlooptimercontext
url: https://developer.apple.com/documentation/corefoundation/cfrunlooptimercontext
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopTimerContext

*Structure*

A structure that contains program-defined data and callbacks with which you can configure a CFRunLoopTimer’s behavior.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFRunLoopTimerContext
```

## Topics

### Initializers

- [`init()`](cfrunlooptimercontext/init().md)
- [`init(version:info:retain:release:copyDescription:)`](cfrunlooptimercontext/init(version_info_retain_release_copydescription_)~ce54f1.md)

### Instance Properties

- [`copyDescription`](cfrunlooptimercontext/copydescription.md) — A copy description callback for your program-defined `info` pointer. Can be `NULL`.
- [`info`](cfrunlooptimercontext/info.md) — An arbitrary pointer to program-defined data, which can be associated with the run loop timer at creation time. This pointer is passed to all the callbacks defined in the context.
- [`release`](cfrunlooptimercontext/release.md) — A release callback for your program-defined `info` pointer. Can be `NULL`.
- [`retain`](cfrunlooptimercontext/retain.md) — A retain callback for your program-defined `info` pointer. Can be `NULL`.
- [`version`](cfrunlooptimercontext/version.md) — Version number of the structure. Must be 0.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
