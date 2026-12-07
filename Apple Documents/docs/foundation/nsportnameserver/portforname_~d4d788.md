---
title: "portForName:"
path: /documentation/foundation/nsportnameserver/portforname:
url: https://developer.apple.com/documentation/foundation/nsportnameserver/portforname:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# portForName:

*Instance Method*

Looks up and returns the port registered under the specified name on the local host.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (NSPort *) portForName:(NSString *) name;
```

## Parameters

- `name`: The name of the desired port.

## Return Value

The port associated with `portName` on the local host. Returns `nil` if no such port exists.

## Discussion

Invokes [`portForName:host:`](portforname_host_~1e57a5.md) with `nil` as the host name.

## See Also

### Looking up Ports

- [`portForName:host:`](portforname_host_~1e57a5.md) — Looks up and returns the port registered under the specified name on a specified host. *(deprecated)*
