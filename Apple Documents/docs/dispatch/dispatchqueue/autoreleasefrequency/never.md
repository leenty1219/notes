---
title: "DispatchQueue.AutoreleaseFrequency.never"
path: /documentation/dispatch/dispatchqueue/autoreleasefrequency/never
url: https://developer.apple.com/documentation/dispatch/dispatchqueue/autoreleasefrequency/never
kind: case
module: Dispatch
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS, watchOS 3.0+"
---

# DispatchQueue.AutoreleaseFrequency.never

*Case*

The queue does not set up an autorelease pool around executed blocks.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS, watchOS 3.0+

```swift
case never
```

## Discussion

This option is the default behavior for the system-defined global queues.

## See Also

### Autorelease Frequencies

- [`DispatchQueue.AutoreleaseFrequency.inherit`](inherit.md) — The queue inherits its autorelease frequency from its target queue.
- [`DispatchQueue.AutoreleaseFrequency.workItem`](workitem.md) — The queue configures an autorelease pool before the execution of a block, and releases the objects in that pool after the block finishes executing.
