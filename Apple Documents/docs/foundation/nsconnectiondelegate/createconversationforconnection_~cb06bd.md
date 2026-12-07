---
title: "createConversationForConnection:"
path: /documentation/foundation/nsconnectiondelegate/createconversationforconnection:
url: https://developer.apple.com/documentation/foundation/nsconnectiondelegate/createconversationforconnection:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# createConversationForConnection:

*Instance Method*

Returns an arbitrary object identifying a new conversation being created for the connection in the current thread.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (id) createConversationForConnection:(NSConnection *) conn;
```

## Parameters

- `conn`: The connection object for which the receiver is the delegate.

## Return Value

An arbitrary object identifying a new conversation being created for the connection in the current thread.

## Discussion

New conversations are created only if [`independentConversationQueueing`](../nsconnection/independentconversationqueueing.md) is [`true`](../../swift/true.md) for `conn`. If you do not implement this method, `NSConnection` object creates an instance of `NSObject`.

## See Also

### Related Documentation

- [`currentConversation`](../nsconnection/currentconversation.md) — Returns a token object representing any conversation in progress in the current thread. *(deprecated)*

### Responding to a Connection

- [`connection:shouldMakeNewConnection:`](connection_shouldmakenewconnection_~8a7d9b.md) — Returns a Boolean value that indicates whether the parent connection should allow a given new connection to be created. *(deprecated)*
- [`connection:handleRequest:`](connection_handlerequest_~ee9de0.md) — This method should be implemented by `NSConnection` object delegates that want to intercept distant object requests. *(deprecated)*
- [`makeNewConnection:sender:`](makenewconnection_sender_~308903.md) — Returns a Boolean value that indicates whether the parent should allow a given new connection to be created and configured. *(deprecated)*
