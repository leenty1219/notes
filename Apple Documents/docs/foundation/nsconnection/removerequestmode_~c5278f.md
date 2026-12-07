---
title: "removeRequestMode:"
path: /documentation/foundation/nsconnection/removerequestmode:
url: https://developer.apple.com/documentation/foundation/nsconnection/removerequestmode:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# removeRequestMode:

*Instance Method*

Removes `mode` from the set of run-loop input modes the receiver uses for connection requests.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (void) removeRequestMode:(NSString *) rmode;
```

## Parameters

- `rmode`: The mode to remove from the set of run-loop input modes the receiver uses for connection requests.

## See Also

### Related Documentation

- [`remove(_:forMode:)`](../runloop/remove(__formode_)~17db96.md) — Removes a port from the specified input mode of the run loop.

### Configuring Instances

- [`requestTimeout`](requesttimeout.md) — The timeout interval for outgoing remote messages. *(deprecated)*
- [`replyTimeout`](replytimeout.md) — The timeout interval for replies to outgoing remote messages. *(deprecated)*
- [`independentConversationQueueing`](independentconversationqueueing.md) — A Boolean value that indicates whether the receiver handles remote messages atomically. *(deprecated)*
- [`addRequestMode:`](addrequestmode_~e3b8a2.md) — Adds `mode` to the set of run-loop input modes that the receiver uses for connection requests. *(deprecated)*
- [`requestModes`](requestmodes-c.property.md) — The set of request modes the receiver’s receive port is registered for with its `NSRunLoop` object. *(deprecated)*
- [`invalidate`](invalidate.md) — Invalidates the receiver. *(deprecated)*
- [`valid`](valid.md) — A Boolean value that indicates whether the receiver is known to be valid. *(deprecated)*
