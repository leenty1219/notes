---
title: "CFRunLoopObserverContext"
path: /documentation/corefoundation/cfrunloopobservercontext
url: https://developer.apple.com/documentation/corefoundation/cfrunloopobservercontext
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopObserverContext

*Structure*

A structure that contains program-defined data and callbacks with which you can configure a CFRunLoopObserver object’s behavior.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFRunLoopObserverContext
```

## Topics

### Initializers

- [`init()`](cfrunloopobservercontext/init().md)
- [`init(version:info:retain:release:copyDescription:)`](cfrunloopobservercontext/init(version_info_retain_release_copydescription_)~ce54f1.md)

### Instance Properties

- [`copyDescription`](cfrunloopobservercontext/copydescription.md) — A copy description callback for your program-defined `info` pointer. Can be `NULL`.
- [`info`](cfrunloopobservercontext/info.md) — An arbitrary pointer to program-defined data, which can be associated with the run loop observer at creation time. This pointer is passed to all the callbacks defined in the context.
- [`release`](cfrunloopobservercontext/release.md) — A release callback for your program-defined `info` pointer. Can be `NULL`.
- [`retain`](cfrunloopobservercontext/retain.md) — A retain callback for your program-defined `info` pointer. Can be `NULL`.
- [`version`](cfrunloopobservercontext/version.md) — Version number of the structure. Must be `0`.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
