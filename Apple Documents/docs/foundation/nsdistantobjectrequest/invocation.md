---
title: "invocation"
path: /documentation/foundation/nsdistantobjectrequest/invocation
url: https://developer.apple.com/documentation/foundation/nsdistantobjectrequest/invocation
kind: property
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# invocation

*Instance Property*

Returns the `NSInvocation` object for the request.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
@property (retain, readonly) NSInvocation * invocation;
```

## Return Value

The `NSInvocation` object for the request.

## See Also

### Getting Information About a Request

- [`connection`](connection.md) — Returns the `NSConnection` object involved in the request. *(deprecated)*
- [`conversation`](conversation.md) — Returns the token object representing the conversation in which the receiver was created. *(deprecated)*
