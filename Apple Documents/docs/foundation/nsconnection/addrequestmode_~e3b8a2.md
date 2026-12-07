---
title: "addRequestMode:"
path: /documentation/foundation/nsconnection/addrequestmode:
url: https://developer.apple.com/documentation/foundation/nsconnection/addrequestmode:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# addRequestMode:

*Instance Method*

Adds `mode` to the set of run-loop input modes that the receiver uses for connection requests.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (void) addRequestMode:(NSString *) rmode;
```

## Parameters

- `rmode`: The mode to add to the receiver.

## Discussion

The default input mode is `NSDefaultRunLoopMode`. See the [`RunLoop`](../runloop.md) class specification for more information on input modes.

## See Also

### Related Documentation

- [`add(_:forMode:)`](../runloop/add(__formode_)-6z982~9f21e8.md) — Adds a port as an input source to the specified mode of the run loop.

### Configuring Instances

- [`requestTimeout`](requesttimeout.md) — The timeout interval for outgoing remote messages. *(deprecated)*
- [`replyTimeout`](replytimeout.md) — The timeout interval for replies to outgoing remote messages. *(deprecated)*
- [`independentConversationQueueing`](independentconversationqueueing.md) — A Boolean value that indicates whether the receiver handles remote messages atomically. *(deprecated)*
- [`removeRequestMode:`](removerequestmode_~c5278f.md) — Removes `mode` from the set of run-loop input modes the receiver uses for connection requests. *(deprecated)*
- [`requestModes`](requestmodes-c.property.md) — The set of request modes the receiver’s receive port is registered for with its `NSRunLoop` object. *(deprecated)*
- [`invalidate`](invalidate.md) — Invalidates the receiver. *(deprecated)*
- [`valid`](valid.md) — A Boolean value that indicates whether the receiver is known to be valid. *(deprecated)*
