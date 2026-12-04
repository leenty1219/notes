---
title: "dispatch_source_testcancel"
path: /documentation/dispatch/dispatch_source_testcancel
url: https://developer.apple.com/documentation/dispatch/dispatch_source_testcancel
kind: func
module: Dispatch
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# dispatch_source_testcancel

*Function*

Tests whether the given dispatch source has been canceled.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern intptr_t dispatch_source_testcancel(dispatch_source_t source);
```

## Parameters

- `source`: The dispatch source to be tested. This parameter cannot be `NULL`.

## Return Value

Non-zero if canceled and zero if not canceled.

## Discussion

Your application can use this function to test whether a dispatch source object has been canceled by a call to [`dispatch_source_cancel`](dispatch_source_cancel.md). The result of this function is non-zero immediately after [`dispatch_source_cancel`](dispatch_source_cancel.md) has been called.

## See Also

### Canceling a Dispatch Source

- [`dispatch_source_cancel`](dispatch_source_cancel.md) — Asynchronously cancels the dispatch source, preventing any further invocation of its event handler block.
