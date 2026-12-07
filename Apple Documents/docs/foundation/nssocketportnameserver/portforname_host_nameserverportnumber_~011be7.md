---
title: "portForName:host:nameServerPortNumber:"
path: /documentation/foundation/nssocketportnameserver/portforname:host:nameserverportnumber:
url: https://developer.apple.com/documentation/foundation/nssocketportnameserver/portforname:host:nameserverportnumber:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.13)"
---

# portForName:host:nameServerPortNumber:

*Instance Method*

Looks up and returns the port registered under the specified name on a specified host.

**Availability:** macOS 10.0+ (deprecated 10.13)

```occ
- (NSPort *) portForName:(NSString *) name host:(NSString *) host nameServerPortNumber:(uint16_t) portNumber;
```

## Parameters

- `name`: The name of the desired port.
- `host`: The name of the host. `hostName` is an Internet domain name (for example, “`sales.anycorp.com`”) or IP address (IPv4 or IPv6). If `hostName` is `nil` or empty, the local host is checked. If `hostName` is `@”*”`, all hosts on the local network are checked.
- `portNumber`: The `portNumber` parameter is ignored.

## Return Value

The port associated with `portName` on the host `hostName`. Returns `nil` if no such port exists.

## See Also

### Related Documentation

- [`registerPort:name:nameServerPortNumber:`](registerport_name_nameserverportnumber_~850a3d.md) — Registers a given port as a network service with the specified name in the local domain. *(deprecated)*

### Looking up Ports

- [`portForName:`](portforname_~d4d788.md) — Looks up and returns the port registered under the specified name on the local host. *(deprecated)*
- [`portForName:host:`](portforname_host_~1e57a5.md) — Looks up and returns the port registered under the specified name on a specified host. *(deprecated)*
