---
title: "DISPATCH_CURRENT_QUEUE_LABEL"
path: /documentation/dispatch/dispatch_current_queue_label
url: https://developer.apple.com/documentation/dispatch/dispatch_current_queue_label
kind: macro
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DISPATCH_CURRENT_QUEUE_LABEL

*Macro*

Pass this constant to the [`dispatch_queue_get_label`](dispatch_queue_get_label.md) function to retrieve the label of the current queue.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
#define DISPATCH_CURRENT_QUEUE_LABEL
```

## See Also

### Managing Queue Attributes

- [`dispatch_queue_get_label`](dispatch_queue_get_label.md) — Returns the label you assigned to the dispatch queue at creation time.
- [`setTarget(queue:)`](dispatchobject/settarget(queue_)~e15891.md) — Specifies the dispatch queue on which to perform work associated with the current object.
