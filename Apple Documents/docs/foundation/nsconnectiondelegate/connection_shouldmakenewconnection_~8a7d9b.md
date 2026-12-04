---
title: "connection:shouldMakeNewConnection:"
path: /documentation/foundation/nsconnectiondelegate/connection:shouldmakenewconnection:
url: https://developer.apple.com/documentation/foundation/nsconnectiondelegate/connection:shouldmakenewconnection:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# connection:shouldMakeNewConnection:

*Instance Method*

Returns a Boolean value that indicates whether the parent connection should allow a given new connection to be created.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (BOOL) connection:(NSConnection *) ancestor shouldMakeNewConnection:(NSConnection *) conn;
```

## Parameters

- `ancestor`: The connection object for which the receiver is the delegate.
- `conn`: The new connection.

## Return Value

[`true`](../../swift/true.md) if `ancestor` should allow `conn` to be created and set up, [`false`](../../swift/false.md) if `ancestor` should refuse and immediately release `conn`.

## Discussion

Use this method to limit the amount of `NSConnection` objects created in your application or to change the parameters of child `NSConnection` objects.

Use [`NSConnectionDidInitializeNotification`](../nsconnectiondidinitializenotification.md) instead of this delegate method if possible.

## See Also

### Responding to a Connection

- [`connection:handleRequest:`](connection_handlerequest_~ee9de0.md) — This method should be implemented by `NSConnection` object delegates that want to intercept distant object requests. *(deprecated)*
- [`createConversationForConnection:`](createconversationforconnection_~cb06bd.md) — Returns an arbitrary object identifying a new conversation being created for the connection in the current thread. *(deprecated)*
- [`makeNewConnection:sender:`](makenewconnection_sender_~308903.md) — Returns a Boolean value that indicates whether the parent should allow a given new connection to be created and configured. *(deprecated)*
