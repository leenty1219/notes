---
title: "removeConnection:fromRunLoop:forMode:"
path: /documentation/foundation/nsport/removeconnection:fromrunloop:formode:
url: https://developer.apple.com/documentation/foundation/nsport/removeconnection:fromrunloop:formode:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# removeConnection:fromRunLoop:forMode:

*Instance Method*

Removes the receiver from the list of ports monitored by `runLoop` in the given input mode, `mode`.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (void) removeConnection:(NSConnection *) conn fromRunLoop:(NSRunLoop *) runLoop forMode:(NSRunLoopMode) mode;
```

## Parameters

- `conn`: The connection object that invoked this method.
- `runLoop`: The run loop to which to add the receiver.
- `mode`: The run loop mode in which to add the receiver.

## Discussion

You should not call this method directly. The method is provided for subclassers who wish to provide their own custom types of `NSPort`. The `NSConnection` object, `conn`, calls this method at the appropriate times.

## See Also

### Creating connections

- [`addConnection:toRunLoop:forMode:`](addconnection_torunloop_formode_~e368d2.md) — Adds the receiver to the list of ports monitored by a given run loop for the given input mode. *(deprecated)*
