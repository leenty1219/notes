---
title: "portForName:"
path: /documentation/foundation/nssocketportnameserver/portforname:
url: https://developer.apple.com/documentation/foundation/nssocketportnameserver/portforname:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.13)"
---

# portForName:

*Instance Method*

Looks up and returns the port registered under the specified name on the local host.

**Availability:** macOS 10.0+ (deprecated 10.13)

```occ
- (NSPort *) portForName:(NSString *) name;
```

## Parameters

- `name`: The name of the desired port.

## Return Value

The port associated with `portName` on the local host. Returns `nil` if no such port exists.

## Discussion

Invokes [`portForName:host:nameServerPortNumber:`](portforname_host_nameserverportnumber_~011be7.md) with `nil` as the host name and 0 as the name server port number.

## See Also

### Looking up Ports

- [`portForName:host:`](portforname_host_~1e57a5.md) — Looks up and returns the port registered under the specified name on a specified host. *(deprecated)*
- [`portForName:host:nameServerPortNumber:`](portforname_host_nameserverportnumber_~011be7.md) — Looks up and returns the port registered under the specified name on a specified host. *(deprecated)*
