---
title: "makeNewConnection:sender:"
path: /documentation/foundation/nsconnectiondelegate/makenewconnection:sender:
url: https://developer.apple.com/documentation/foundation/nsconnectiondelegate/makenewconnection:sender:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# makeNewConnection:sender:

*Instance Method*

Returns a Boolean value that indicates whether the parent should allow a given new connection to be created and configured.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (BOOL) makeNewConnection:(NSConnection *) conn sender:(NSConnection *) ancestor;
```

## Parameters

- `conn`: The new connection.
- `ancestor`: The parent connection.

## Return Value

[`true`](../../swift/true.md) if `ancestor` should allow `conn` to be created and configured, [`false`](../../swift/false.md) if `ancestor` should refuse and immediately release `conn`.

## Discussion

Use this method to limit the number of `NSConnection` objects created in your application or to change the parameters of child `NSConnection` objects.

Use [`NSConnectionDidInitializeNotification`](../nsconnectiondidinitializenotification.md) instead of this delegate method if possible.

## See Also

### Responding to a Connection

- [`connection:shouldMakeNewConnection:`](connection_shouldmakenewconnection_~8a7d9b.md) — Returns a Boolean value that indicates whether the parent connection should allow a given new connection to be created. *(deprecated)*
- [`connection:handleRequest:`](connection_handlerequest_~ee9de0.md) — This method should be implemented by `NSConnection` object delegates that want to intercept distant object requests. *(deprecated)*
- [`createConversationForConnection:`](createconversationforconnection_~cb06bd.md) — Returns an arbitrary object identifying a new conversation being created for the connection in the current thread. *(deprecated)*
