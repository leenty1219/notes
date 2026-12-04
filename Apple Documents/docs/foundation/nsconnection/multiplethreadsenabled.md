---
title: "multipleThreadsEnabled"
path: /documentation/foundation/nsconnection/multiplethreadsenabled
url: https://developer.apple.com/documentation/foundation/nsconnection/multiplethreadsenabled
kind: property
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# multipleThreadsEnabled

*Instance Property*

A Boolean value that indicates whether the receiver supports requests from multiple threads.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
@property (readonly) BOOL multipleThreadsEnabled;
```

## Return Value

[`true`](../../swift/true.md) if the receiver supports requests from multiple threads.

## Discussion

[`true`](../../swift/true.md) if the receiver supports requests from multiple threads, otherwise [`false`](../../swift/false.md).

The default is [`true`](../../swift/true.md).

## See Also

### Running the Connection in a New Thread

- [`runInNewThread`](runinnewthread.md) — Creates and starts a new `NSThread` object and then runs the receiving connection in the new thread. *(deprecated)*
- [`enableMultipleThreads`](enablemultiplethreads.md) — Configures the receiver to allow requests from multiple threads to the remote object, without requiring each thread to each maintain its own connection. *(deprecated)*
- [`addRunLoop:`](addrunloop_~811ea3.md) — Adds the specified run loop to the list of run loops the receiver monitors and from which it responds to requests. *(deprecated)*
- [`removeRunLoop:`](removerunloop_~197cdc.md) — Removes a given `NSRunLoop` object from the list of run loops the receiver monitors and from which it responds to requests. *(deprecated)*
