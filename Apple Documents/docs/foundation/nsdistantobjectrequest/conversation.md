---
title: "conversation"
path: /documentation/foundation/nsdistantobjectrequest/conversation
url: https://developer.apple.com/documentation/foundation/nsdistantobjectrequest/conversation
kind: property
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# conversation

*Instance Property*

Returns the token object representing the conversation in which the receiver was created.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
@property (retain, readonly) id conversation;
```

## Return Value

The token object representing the conversation in which the receiver was created.

## Discussion

If both ends of the distributed objects connection has [`independentConversationQueueing`](../nsconnection/independentconversationqueueing.md) set to [`false`](../../swift/false.md) (the default), the conversation object is always `nil`. Otherwise, it is either a proxy (or a copy) of the object created by the sender of the message or a locally created object, depending which end of the connection has independent queueing on.

## See Also

### Getting Information About a Request

- [`connection`](connection.md) — Returns the `NSConnection` object involved in the request. *(deprecated)*
- [`invocation`](invocation.md) — Returns the `NSInvocation` object for the request. *(deprecated)*
