---
title: "enableMultipleThreads"
path: /documentation/foundation/nsconnection/enablemultiplethreads
url: https://developer.apple.com/documentation/foundation/nsconnection/enablemultiplethreads
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# enableMultipleThreads

*Instance Method*

Configures the receiver to allow requests from multiple threads to the remote object, without requiring each thread to each maintain its own connection.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (void) enableMultipleThreads;
```

## Discussion

In macOS 10.5 and later, multiple thread support is enabled by default and this method does nothing.

## See Also

### Running the Connection in a New Thread

- [`runInNewThread`](runinnewthread.md) — Creates and starts a new `NSThread` object and then runs the receiving connection in the new thread. *(deprecated)*
- [`multipleThreadsEnabled`](multiplethreadsenabled.md) — A Boolean value that indicates whether the receiver supports requests from multiple threads. *(deprecated)*
- [`addRunLoop:`](addrunloop_~811ea3.md) — Adds the specified run loop to the list of run loops the receiver monitors and from which it responds to requests. *(deprecated)*
- [`removeRunLoop:`](removerunloop_~197cdc.md) — Removes a given `NSRunLoop` object from the list of run loops the receiver monitors and from which it responds to requests. *(deprecated)*
