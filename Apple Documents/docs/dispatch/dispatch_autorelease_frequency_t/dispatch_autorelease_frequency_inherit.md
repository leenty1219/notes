---
title: "DISPATCH_AUTORELEASE_FREQUENCY_INHERIT"
path: /documentation/dispatch/dispatch_autorelease_frequency_t/dispatch_autorelease_frequency_inherit
url: https://developer.apple.com/documentation/dispatch/dispatch_autorelease_frequency_t/dispatch_autorelease_frequency_inherit
kind: case
module: Dispatch
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# DISPATCH_AUTORELEASE_FREQUENCY_INHERIT

*Enumeration Case*

The queue inherits its autorelease frequency from its target queue.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```occ
DISPATCH_AUTORELEASE_FREQUENCY_INHERIT
```

## Discussion

This option is the default behavior for queues you create.

## See Also

### Autorelease Frequency Options

- [`DISPATCH_AUTORELEASE_FREQUENCY_WORK_ITEM`](dispatch_autorelease_frequency_work_item.md) — The queue configures an autorelease pool before the execution of a block and releases the objects in that pool after the block finishes executing.
- [`DISPATCH_AUTORELEASE_FREQUENCY_NEVER`](dispatch_autorelease_frequency_never.md) — The queue does not set up an autorelease pool around executed blocks.
