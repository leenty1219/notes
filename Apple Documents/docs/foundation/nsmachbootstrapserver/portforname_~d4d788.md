---
title: "portForName:"
path: /documentation/foundation/nsmachbootstrapserver/portforname:
url: https://developer.apple.com/documentation/foundation/nsmachbootstrapserver/portforname:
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

## See Also

### Looking up Ports

- [`portForName:host:`](portforname_host_~1e57a5.md) — Looks up and returns the port registered under the specified name. *(deprecated)*
- [`servicePortWithName:`](serviceportwithname_~f24f19.md) — Looks up and returns the port for the vended service that is registered under the specified name. *(deprecated)*
