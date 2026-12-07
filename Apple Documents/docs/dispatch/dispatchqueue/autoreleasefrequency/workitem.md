---
title: "DispatchQueue.AutoreleaseFrequency.workItem"
path: /documentation/dispatch/dispatchqueue/autoreleasefrequency/workitem
url: https://developer.apple.com/documentation/dispatch/dispatchqueue/autoreleasefrequency/workitem
kind: case
module: Dispatch
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS, watchOS 3.0+"
---

# DispatchQueue.AutoreleaseFrequency.workItem

*Case*

The queue configures an autorelease pool before the execution of a block, and releases the objects in that pool after the block finishes executing.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS, watchOS 3.0+

```swift
case workItem
```

## See Also

### Autorelease Frequencies

- [`DispatchQueue.AutoreleaseFrequency.inherit`](inherit.md) — The queue inherits its autorelease frequency from its target queue.
- [`DispatchQueue.AutoreleaseFrequency.never`](never.md) — The queue does not set up an autorelease pool around executed blocks.
