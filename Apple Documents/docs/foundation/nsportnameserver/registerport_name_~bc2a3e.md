---
title: "registerPort:name:"
path: /documentation/foundation/nsportnameserver/registerport:name:
url: https://developer.apple.com/documentation/foundation/nsportnameserver/registerport:name:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# registerPort:name:

*Instance Method*

Makes a given port available on the network under a specified name.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (BOOL) registerPort:(NSPort *) port name:(NSString *) name;
```

## Parameters

- `port`: The port to make available.
- `name`: The name for the port.

## Return Value

[`true`](../../swift/true.md) if successful, [`false`](../../swift/false.md) otherwise (for example, if another `NSPort` object  has already been registered under `name`).

## Discussion

A port can be registered under multiple names. If it is, it must be unregistered for each name with [`removePortForName:`](removeportforname_~372205.md) to make it completely unavailable.

## See Also

### Registering Ports

- [`removePortForName:`](removeportforname_~372205.md) — Unregisters the port for a given name on the local host. *(deprecated)*
