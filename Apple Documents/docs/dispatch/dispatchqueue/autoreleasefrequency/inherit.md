---
title: "DispatchQueue.AutoreleaseFrequency.inherit"
path: /documentation/dispatch/dispatchqueue/autoreleasefrequency/inherit
url: https://developer.apple.com/documentation/dispatch/dispatchqueue/autoreleasefrequency/inherit
kind: case
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchQueue.AutoreleaseFrequency.inherit

*Case*

The queue inherits its autorelease frequency from its target queue.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case inherit
```

## Discussion

This option is the default behavior for queues you create.

## See Also

### Autorelease Frequencies

- [`DispatchQueue.AutoreleaseFrequency.workItem`](workitem.md) — The queue configures an autorelease pool before the execution of a block, and releases the objects in that pool after the block finishes executing.
- [`DispatchQueue.AutoreleaseFrequency.never`](never.md) — The queue does not set up an autorelease pool around executed blocks.
