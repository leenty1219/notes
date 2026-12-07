---
title: "registerPort:name:"
path: /documentation/foundation/nssocketportnameserver/registerport:name:
url: https://developer.apple.com/documentation/foundation/nssocketportnameserver/registerport:name:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.13)"
---

# registerPort:name:

*Instance Method*

Registers a given port as a network service with the specified name in the local domain.

**Availability:** macOS 10.0+ (deprecated 10.13)

```occ
- (BOOL) registerPort:(NSPort *) port name:(NSString *) name;
```

## Parameters

- `port`: The port to make available.
- `name`: The name for the port.

## Return Value

[`true`](../../swift/true.md) if successful, [`false`](../../swift/false.md) otherwise.

## Discussion

Invokes [`registerPort:name:nameServerPortNumber:`](registerport_name_nameserverportnumber_~850a3d.md) with 0 as the name server port number.

## See Also

### Registering and Removing Ports

- [`registerPort:name:nameServerPortNumber:`](registerport_name_nameserverportnumber_~850a3d.md) — Registers a given port as a network service with the specified name in the local domain. *(deprecated)*
- [`removePortForName:`](removeportforname_~372205.md) — Unregisters the port for a given name on the local host. *(deprecated)*
