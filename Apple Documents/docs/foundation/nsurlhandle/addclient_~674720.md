---
title: "addClient:"
path: /documentation/foundation/nsurlhandle/addclient:
url: https://developer.apple.com/documentation/foundation/nsurlhandle/addclient:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# addClient:

*Instance Method*

Adds a client of the URL handle.

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
- (void) addClient:(id<NSURLHandleClient>) client;
```

## Parameters

- `client`: An object conforming to the `NSURLHandleClient` protocol.

## See Also

### Managing clients

- [`removeClient:`](removeclient_~1af7c6.md) — Removes `client` as an `NSURLHandleClient` of the receiver. *(deprecated)*
