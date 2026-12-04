---
title: "currentConversation"
path: /documentation/foundation/nsconnection/currentconversation
url: https://developer.apple.com/documentation/foundation/nsconnection/currentconversation
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# currentConversation

*Type Method*

Returns a token object representing any conversation in progress in the current thread.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
+ (id) currentConversation;
```

## Return Value

A token object representing any conversation in progress in the current thread, or `nil` if there is no conversation in progress.

## See Also

### Related Documentation

- [`createConversationForConnection:`](../nsconnectiondelegate/createconversationforconnection_~cb06bd.md) — Returns an arbitrary object identifying a new conversation being created for the connection in the current thread. *(deprecated)*
