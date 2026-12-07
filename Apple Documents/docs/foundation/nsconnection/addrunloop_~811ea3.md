---
title: "addRunLoop:"
path: /documentation/foundation/nsconnection/addrunloop:
url: https://developer.apple.com/documentation/foundation/nsconnection/addrunloop:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# addRunLoop:

*Instance Method*

Adds the specified run loop to the list of run loops the receiver monitors and from which it responds to requests.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (void) addRunLoop:(NSRunLoop *) runloop;
```

## Parameters

- `runloop`: The run loop to add to the receiver.

## Discussion

This method is invoked automatically when a request comes in from a new run loop if [`enableMultipleThreads`](enablemultiplethreads.md) has been set.

## See Also

### Running the Connection in a New Thread

- [`runInNewThread`](runinnewthread.md) — Creates and starts a new `NSThread` object and then runs the receiving connection in the new thread. *(deprecated)*
- [`enableMultipleThreads`](enablemultiplethreads.md) — Configures the receiver to allow requests from multiple threads to the remote object, without requiring each thread to each maintain its own connection. *(deprecated)*
- [`multipleThreadsEnabled`](multiplethreadsenabled.md) — A Boolean value that indicates whether the receiver supports requests from multiple threads. *(deprecated)*
- [`removeRunLoop:`](removerunloop_~197cdc.md) — Removes a given `NSRunLoop` object from the list of run loops the receiver monitors and from which it responds to requests. *(deprecated)*
