---
title: "valid"
path: /documentation/foundation/nsconnection/valid
url: https://developer.apple.com/documentation/foundation/nsconnection/valid
kind: property
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# valid

*Instance Property*

A Boolean value that indicates whether the receiver is known to be valid.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
@property (readonly, getter=isValid) BOOL valid;
```

## Discussion

[`true`](../../swift/true.md) if the receiver is known to be valid, otherwise [`false`](../../swift/false.md).

An `NSConnection` object becomes invalid when either of its ports becomes invalid, but only notes that it has become invalid when it tries to send or receive a message. When this happens it posts an [`NSConnectionDidDieNotification`](../nsconnectiondiddienotification.md) to the default notification center.

## See Also

### Related Documentation

- [`isValid`](../port/isvalid.md) — A Boolean value that indicates whether the receiver is valid.

### Configuring Instances

- [`requestTimeout`](requesttimeout.md) — The timeout interval for outgoing remote messages. *(deprecated)*
- [`replyTimeout`](replytimeout.md) — The timeout interval for replies to outgoing remote messages. *(deprecated)*
- [`independentConversationQueueing`](independentconversationqueueing.md) — A Boolean value that indicates whether the receiver handles remote messages atomically. *(deprecated)*
- [`addRequestMode:`](addrequestmode_~e3b8a2.md) — Adds `mode` to the set of run-loop input modes that the receiver uses for connection requests. *(deprecated)*
- [`removeRequestMode:`](removerequestmode_~c5278f.md) — Removes `mode` from the set of run-loop input modes the receiver uses for connection requests. *(deprecated)*
- [`requestModes`](requestmodes-c.property.md) — The set of request modes the receiver’s receive port is registered for with its `NSRunLoop` object. *(deprecated)*
- [`invalidate`](invalidate.md) — Invalidates the receiver. *(deprecated)*
