---
title: "portForName:host:"
path: /documentation/foundation/nssocketportnameserver/portforname:host:
url: https://developer.apple.com/documentation/foundation/nssocketportnameserver/portforname:host:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.13)"
---

# portForName:host:

*Instance Method*

Looks up and returns the port registered under the specified name on a specified host.

**Availability:** macOS 10.0+ (deprecated 10.13)

```occ
- (NSPort *) portForName:(NSString *) name host:(NSString *) host;
```

## Parameters

- `name`: The name of the desired port.
- `host`: The name of the host. `hostName` is an Internet domain name (for example, “`sales.anycorp.com`”). If `hostName` is `nil` or empty, the local host is checked.

## Return Value

The port associated with `portName` on the host `hostName`. Returns `nil` if no such port exists.

## Discussion

Invokes [`portForName:host:nameServerPortNumber:`](portforname_host_nameserverportnumber_~011be7.md) with 0 as the name server port number.

## See Also

### Looking up Ports

- [`portForName:`](portforname_~d4d788.md) — Looks up and returns the port registered under the specified name on the local host. *(deprecated)*
- [`portForName:host:nameServerPortNumber:`](portforname_host_nameserverportnumber_~011be7.md) — Looks up and returns the port registered under the specified name on a specified host. *(deprecated)*
