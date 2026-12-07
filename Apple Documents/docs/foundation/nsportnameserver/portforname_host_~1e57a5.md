---
title: "portForName:host:"
path: /documentation/foundation/nsportnameserver/portforname:host:
url: https://developer.apple.com/documentation/foundation/nsportnameserver/portforname:host:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# portForName:host:

*Instance Method*

Looks up and returns the port registered under the specified name on a specified host.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (NSPort *) portForName:(NSString *) name host:(NSString *) host;
```

## Parameters

- `name`: The name of the desired port.
- `host`: The name of the host. `host` is an Internet domain name (for example, “`sales.anycorp.com`”). If `host` is `nil` or empty, the local host is checked.

## Return Value

The port associated with `name` on the host `host`. Returns `nil` if no such port exists.

## See Also

### Looking up Ports

- [`portForName:`](portforname_~d4d788.md) — Looks up and returns the port registered under the specified name on the local host. *(deprecated)*
