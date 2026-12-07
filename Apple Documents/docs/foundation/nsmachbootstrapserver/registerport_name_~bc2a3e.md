---
title: "registerPort:name:"
path: /documentation/foundation/nsmachbootstrapserver/registerport:name:
url: https://developer.apple.com/documentation/foundation/nsmachbootstrapserver/registerport:name:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# registerPort:name:

*Instance Method*

Registers a port with a specified name.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (BOOL) registerPort:(NSPort *) port name:(NSString *) name;
```

## Parameters

- `port`: The port object to register with the bootstrap server.
- `name`: The name to associate with `port`.

## Return Value

[`true`](../../swift/true.md) if the registration succeeded, [`false`](../../swift/false.md) otherwise.

## Discussion

Once registered, a port cannot be unregistered; instead, you need to invalidate the port.
