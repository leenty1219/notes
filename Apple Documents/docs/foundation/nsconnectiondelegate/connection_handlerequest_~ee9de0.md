---
title: "connection:handleRequest:"
path: /documentation/foundation/nsconnectiondelegate/connection:handlerequest:
url: https://developer.apple.com/documentation/foundation/nsconnectiondelegate/connection:handlerequest:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# connection:handleRequest:

*Instance Method*

This method should be implemented by `NSConnection` object delegates that want to intercept distant object requests.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (BOOL) connection:(NSConnection *) connection handleRequest:(NSDistantObjectRequest *) doreq;
```

## Parameters

- `connection`: The connection object for which the receiver is the delegate.
- `doreq`: The distant object request.

## Return Value

[`true`](../../swift/true.md) if the request was handled by the delegate, [`false`](../../swift/false.md) if the request should proceed as if the delegate did not intercept it.

## See Also

### Responding to a Connection

- [`connection:shouldMakeNewConnection:`](connection_shouldmakenewconnection_~8a7d9b.md) — Returns a Boolean value that indicates whether the parent connection should allow a given new connection to be created. *(deprecated)*
- [`createConversationForConnection:`](createconversationforconnection_~cb06bd.md) — Returns an arbitrary object identifying a new conversation being created for the connection in the current thread. *(deprecated)*
- [`makeNewConnection:sender:`](makenewconnection_sender_~308903.md) — Returns a Boolean value that indicates whether the parent should allow a given new connection to be created and configured. *(deprecated)*
