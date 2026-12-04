---
title: "dispatch_debug"
path: /documentation/dispatch/dispatch_debug
url: https://developer.apple.com/documentation/dispatch/dispatch_debug
kind: func
module: Dispatch
platforms: "iOS 4.0+ (deprecated 6.0), iPadOS 4.0+ (deprecated 6.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.6+ (deprecated 10.9), tvOS, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# dispatch_debug

*Function*

Programmatically logs debug information about a dispatch object.

**Availability:** iOS 4.0+ (deprecated 6.0), iPadOS 4.0+ (deprecated 6.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.6+ (deprecated 10.9), tvOS, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```occ
extern void dispatch_debug(dispatch_object_t object, const char *message, ...);
```

## Parameters

- `object`: The object to introspect.
- `message`: The message to log above and beyond the introspection, in the form of a printf-style format string. The content of this message is appended to the log message separated by a colon, like this: “{*dispatch_object_information*}: *message*”.

## Discussion

Debug information is logged to the Console log.  This information can be useful as a debugging tool to view the internal state (current reference count, suspension count, etc.) of a dispatch object at the time the [`dispatch_debug`](dispatch_debug.md) function is called.

## See Also

### Functions

- [`dispatch_get_current_queue()`](dispatch_get_current_queue().md) — Returns the queue on which the currently executing block is running.
- [`dispatch_debugv(_:_:_:)`](dispatch_debugv(______)~e22390.md)
