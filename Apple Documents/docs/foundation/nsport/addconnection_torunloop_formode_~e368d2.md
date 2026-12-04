---
title: "addConnection:toRunLoop:forMode:"
path: /documentation/foundation/nsport/addconnection:torunloop:formode:
url: https://developer.apple.com/documentation/foundation/nsport/addconnection:torunloop:formode:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# addConnection:toRunLoop:forMode:

*Instance Method*

Adds the receiver to the list of ports monitored by a given run loop for the given input mode.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (void) addConnection:(NSConnection *) conn toRunLoop:(NSRunLoop *) runLoop forMode:(NSRunLoopMode) mode;
```

## Parameters

- `conn`: The connection object that invoked this method.
- `runLoop`: The run loop to which to add the receiver.
- `mode`: The run loop mode in which to add the receiver.

## Discussion

You should not call this method directly. The method is provided for subclassers who wish to provide their own custom types of `NSPort`. The `NSConnection` object, `conn`, calls this method at the appropriate times.

## See Also

### Related Documentation

- [`add(_:forMode:)`](../runloop/add(__formode_)-6z982~9f21e8.md) — Adds a port as an input source to the specified mode of the run loop.

### Creating connections

- [`removeConnection:fromRunLoop:forMode:`](removeconnection_fromrunloop_formode_~217f93.md) — Removes the receiver from the list of ports monitored by `runLoop` in the given input mode, `mode`. *(deprecated)*
