---
title: "dispatch_queue_get_label"
path: /documentation/dispatch/dispatch_queue_get_label
url: https://developer.apple.com/documentation/dispatch/dispatch_queue_get_label
kind: func
module: Dispatch
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# dispatch_queue_get_label

*Function*

Returns the label you assigned to the dispatch queue at creation time.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern const char *dispatch_queue_get_label(dispatch_queue_t queue);
```

## Parameters

- `queue`: The dispatch queue from which to get the label. Specify [`DISPATCH_CURRENT_QUEUE_LABEL`](dispatch_current_queue_label.md) to retrieve the label of the current queue.

## Return Value

The label of the queue, or `NULL` if the queue was not provided a label during initialization.

## See Also

### Managing Queue Attributes

- [`DISPATCH_CURRENT_QUEUE_LABEL`](dispatch_current_queue_label.md) — Pass this constant to the [`dispatch_queue_get_label`](dispatch_queue_get_label.md) function to retrieve the label of the current queue.
- [`setTarget(queue:)`](dispatchobject/settarget(queue_)~e15891.md) — Specifies the dispatch queue on which to perform work associated with the current object.
