---
title: "connection"
path: /documentation/foundation/nsdistantobjectrequest/connection
url: https://developer.apple.com/documentation/foundation/nsdistantobjectrequest/connection
kind: property
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# connection

*Instance Property*

Returns the `NSConnection` object involved in the request.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
@property (retain, readonly) NSConnection * connection;
```

## Return Value

The `NSConnection` object involved in the request.

## See Also

### Related Documentation

- [Distributed Objects Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DistrObjects/DistrObjects.html#//apple_ref/doc/uid/10000102i)

### Getting Information About a Request

- [`conversation`](conversation.md) — Returns the token object representing the conversation in which the receiver was created. *(deprecated)*
- [`invocation`](invocation.md) — Returns the `NSInvocation` object for the request. *(deprecated)*
