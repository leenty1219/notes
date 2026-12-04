---
title: "removeClient:"
path: /documentation/foundation/nsurlhandle/removeclient:
url: https://developer.apple.com/documentation/foundation/nsurlhandle/removeclient:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# removeClient:

*Instance Method*

Removes `client` as an `NSURLHandleClient` of the receiver.

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
- (void) removeClient:(id<NSURLHandleClient>) client;
```

## Parameters

- `client`: An object conforming to the `NSURLHandleClient` protocol.

## See Also

### Managing clients

- [`addClient:`](addclient_~674720.md) — Adds a client of the URL handle. *(deprecated)*
