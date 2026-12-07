---
title: "registerPort:name:nameServerPortNumber:"
path: /documentation/foundation/nssocketportnameserver/registerport:name:nameserverportnumber:
url: https://developer.apple.com/documentation/foundation/nssocketportnameserver/registerport:name:nameserverportnumber:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.13)"
---

# registerPort:name:nameServerPortNumber:

*Instance Method*

Registers a given port as a network service with the specified name in the local domain.

**Availability:** macOS 10.0+ (deprecated 10.13)

```occ
- (BOOL) registerPort:(NSPort *) port name:(NSString *) name nameServerPortNumber:(uint16_t) portNumber;
```

## Parameters

- `port`: The port to make available.
- `name`: The name for the port.
- `portNumber`: The `portNumber` parameter is ignored.

## Return Value

[`true`](../../swift/true.md) if successful, [`false`](../../swift/false.md) otherwise.

## Discussion

If your application has already registered a port under the name `portName`, this method replaces it with `port`.

If the local domain already has a port named `portName` registered, this method could return [`true`](../../swift/true.md) before the name collision is detected. To detect a potential name collision, you can invoke [`portForName:host:`](portforname_host_~1e57a5.md) with a `host` argument of `@"*"` to test if `portName` is already taken. This, however, leaves a race condition wherein another process can register a port under `portName` after [`portForName:host:`](portforname_host_~1e57a5.md) returns but before you register `port`. If this is an unacceptable risk for your application, you can also invoke [`portForName:host:`](portforname_host_~1e57a5.md) some finite time after registering your port to test if you get the same port back.

## See Also

### Related Documentation

- [`portForName:host:nameServerPortNumber:`](portforname_host_nameserverportnumber_~011be7.md) — Looks up and returns the port registered under the specified name on a specified host. *(deprecated)*

### Registering and Removing Ports

- [`registerPort:name:`](registerport_name_~bc2a3e.md) — Registers a given port as a network service with the specified name in the local domain. *(deprecated)*
- [`removePortForName:`](removeportforname_~372205.md) — Unregisters the port for a given name on the local host. *(deprecated)*
