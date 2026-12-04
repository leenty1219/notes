---
title: "requestModes"
path: /documentation/foundation/nsconnection/requestmodes-c.property
url: https://developer.apple.com/documentation/foundation/nsconnection/requestmodes-c.property
kind: property
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# requestModes

*Instance Property*

The set of request modes the receiver’s receive port is registered for with its `NSRunLoop` object.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
@property (copy, readonly) NSArray<NSString *> * requestModes;
```

## Discussion

An array of `NSString` objects that represents the set of request modes the receiver’s receive port is registered for with its [`RunLoop`](../runloop.md) object.

## See Also

### Related Documentation

- [`add(_:forMode:)`](../runloop/add(__formode_)-6z982~9f21e8.md) — Adds a port as an input source to the specified mode of the run loop.

### Configuring Instances

- [`requestTimeout`](requesttimeout.md) — The timeout interval for outgoing remote messages. *(deprecated)*
- [`replyTimeout`](replytimeout.md) — The timeout interval for replies to outgoing remote messages. *(deprecated)*
- [`independentConversationQueueing`](independentconversationqueueing.md) — A Boolean value that indicates whether the receiver handles remote messages atomically. *(deprecated)*
- [`addRequestMode:`](addrequestmode_~e3b8a2.md) — Adds `mode` to the set of run-loop input modes that the receiver uses for connection requests. *(deprecated)*
- [`removeRequestMode:`](removerequestmode_~c5278f.md) — Removes `mode` from the set of run-loop input modes the receiver uses for connection requests. *(deprecated)*
- [`invalidate`](invalidate.md) — Invalidates the receiver. *(deprecated)*
- [`valid`](valid.md) — A Boolean value that indicates whether the receiver is known to be valid. *(deprecated)*
