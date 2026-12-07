---
title: "independentConversationQueueing"
path: /documentation/foundation/nsconnection/independentconversationqueueing
url: https://developer.apple.com/documentation/foundation/nsconnection/independentconversationqueueing
kind: property
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# independentConversationQueueing

*Instance Property*

A Boolean value that indicates whether the receiver handles remote messages atomically.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
@property BOOL independentConversationQueueing;
```

## Discussion

[`true`](../../swift/true.md) if the receiver handles remote messages atomically, otherwise [`false`](../../swift/false.md).

The default is [`false`](../../swift/false.md). An `NSConnection` object normally forwards remote message to the intended recipients as they come in. See [Configuring a Connection](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DistrObjects/Tasks/configuring.html#//apple_ref/doc/uid/20000766) for more information.

## See Also

### Configuring Instances

- [`requestTimeout`](requesttimeout.md) — The timeout interval for outgoing remote messages. *(deprecated)*
- [`replyTimeout`](replytimeout.md) — The timeout interval for replies to outgoing remote messages. *(deprecated)*
- [`addRequestMode:`](addrequestmode_~e3b8a2.md) — Adds `mode` to the set of run-loop input modes that the receiver uses for connection requests. *(deprecated)*
- [`removeRequestMode:`](removerequestmode_~c5278f.md) — Removes `mode` from the set of run-loop input modes the receiver uses for connection requests. *(deprecated)*
- [`requestModes`](requestmodes-c.property.md) — The set of request modes the receiver’s receive port is registered for with its `NSRunLoop` object. *(deprecated)*
- [`invalidate`](invalidate.md) — Invalidates the receiver. *(deprecated)*
- [`valid`](valid.md) — A Boolean value that indicates whether the receiver is known to be valid. *(deprecated)*
