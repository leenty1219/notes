---
title: "invalidate"
path: /documentation/foundation/nsconnection/invalidate
url: https://developer.apple.com/documentation/foundation/nsconnection/invalidate
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# invalidate

*Instance Method*

Invalidates the receiver.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (void) invalidate;
```

## Discussion

After withdrawing the ports the receiver has registered with the current run loop, `invalidate` posts an [`NSConnectionDidDieNotification`](../nsconnectiondiddienotification.md) and then invalidates all remote objects and exported local proxies.

## See Also

### Related Documentation

- [`remove(_:forMode:)`](../runloop/remove(__formode_)~17db96.md) — Removes a port from the specified input mode of the run loop.

### Configuring Instances

- [`requestTimeout`](requesttimeout.md) — The timeout interval for outgoing remote messages. *(deprecated)*
- [`replyTimeout`](replytimeout.md) — The timeout interval for replies to outgoing remote messages. *(deprecated)*
- [`independentConversationQueueing`](independentconversationqueueing.md) — A Boolean value that indicates whether the receiver handles remote messages atomically. *(deprecated)*
- [`addRequestMode:`](addrequestmode_~e3b8a2.md) — Adds `mode` to the set of run-loop input modes that the receiver uses for connection requests. *(deprecated)*
- [`removeRequestMode:`](removerequestmode_~c5278f.md) — Removes `mode` from the set of run-loop input modes the receiver uses for connection requests. *(deprecated)*
- [`requestModes`](requestmodes-c.property.md) — The set of request modes the receiver’s receive port is registered for with its `NSRunLoop` object. *(deprecated)*
- [`valid`](valid.md) — A Boolean value that indicates whether the receiver is known to be valid. *(deprecated)*
