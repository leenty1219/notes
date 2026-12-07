---
title: "removeRunLoop:"
path: /documentation/foundation/nsconnection/removerunloop:
url: https://developer.apple.com/documentation/foundation/nsconnection/removerunloop:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# removeRunLoop:

*Instance Method*

Removes a given `NSRunLoop` object from the list of run loops the receiver monitors and from which it responds to requests.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (void) removeRunLoop:(NSRunLoop *) runloop;
```

## Parameters

- `runloop`: The run loop to remove from the receiver.

## See Also

### Running the Connection in a New Thread

- [`runInNewThread`](runinnewthread.md) — Creates and starts a new `NSThread` object and then runs the receiving connection in the new thread. *(deprecated)*
- [`enableMultipleThreads`](enablemultiplethreads.md) — Configures the receiver to allow requests from multiple threads to the remote object, without requiring each thread to each maintain its own connection. *(deprecated)*
- [`multipleThreadsEnabled`](multiplethreadsenabled.md) — A Boolean value that indicates whether the receiver supports requests from multiple threads. *(deprecated)*
- [`addRunLoop:`](addrunloop_~811ea3.md) — Adds the specified run loop to the list of run loops the receiver monitors and from which it responds to requests. *(deprecated)*
