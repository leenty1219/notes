---
title: "CFRunLoopSourceContext"
path: /documentation/corefoundation/cfrunloopsourcecontext
url: https://developer.apple.com/documentation/corefoundation/cfrunloopsourcecontext
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopSourceContext

*Structure*

A structure that contains program-defined data and callbacks with which you can configure a version 0 CFRunLoopSource’s behavior.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFRunLoopSourceContext
```

## Topics

### Initializers

- [`init()`](cfrunloopsourcecontext/init().md)
- [`init(version:info:retain:release:copyDescription:equal:hash:schedule:cancel:perform:)`](cfrunloopsourcecontext/init(version_info_retain_release_copydescription_equal_hash_schedule_cancel_perform_)~b4c5cc.md)

### Instance Properties

- [`cancel`](cfrunloopsourcecontext/cancel.md)
- [`copyDescription`](cfrunloopsourcecontext/copydescription.md) — A copy description callback for your program-defined `info` pointer. Can be `NULL`.
- [`equal`](cfrunloopsourcecontext/equal.md) — An equality test callback for your program-defined `info` pointer. Can be `NULL`.
- [`hash`](cfrunloopsourcecontext/hash.md) — A hash calculation callback for your program-defined `info` pointer. Can be `NULL`.
- [`info`](cfrunloopsourcecontext/info.md) — An arbitrary pointer to program-defined data, which can be associated with the CFRunLoopSource at creation time. This pointer is passed to all the callbacks defined in the context.
- [`perform`](cfrunloopsourcecontext/perform.md) — A perform callback for the run loop source. This callback is called when the source has fired.
- [`release`](cfrunloopsourcecontext/release.md) — A release callback for your program-defined `info` pointer. Can be `NULL`.
- [`retain`](cfrunloopsourcecontext/retain.md) — A retain callback for your program-defined `info` pointer. Can be `NULL`.
- [`schedule`](cfrunloopsourcecontext/schedule.md) — A scheduling callback for the run loop source. This callback is called when the source is added to a run loop mode. Can be `NULL`.
- [`version`](cfrunloopsourcecontext/version.md) — Version number of the structure. Must be 0.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)

## See Also

### Data Types

- [`CFRunLoopSourceContext1`](cfrunloopsourcecontext1.md) — A structure that contains program-defined data and callbacks with which you can configure a version 1 CFRunLoopSource’s behavior.
