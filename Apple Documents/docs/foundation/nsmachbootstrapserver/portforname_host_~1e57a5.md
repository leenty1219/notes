---
title: "portForName:host:"
path: /documentation/foundation/nsmachbootstrapserver/portforname:host:
url: https://developer.apple.com/documentation/foundation/nsmachbootstrapserver/portforname:host:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# portForName:host:

*Instance Method*

Looks up and returns the port registered under the specified name.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (NSPort *) portForName:(NSString *) name host:(NSString *) host;
```

## Parameters

- `name`: The name of the desired port.
- `host`: Because `NSMachBootstrapServer` is a local-only server; `hostName` must be the empty string or `nil`.

## Return Value

The port associated with `portName` on the local host. Returns `nil` if no such port exists.

## See Also

### Looking up Ports

- [`portForName:`](portforname_~d4d788.md) — Looks up and returns the port registered under the specified name on the local host. *(deprecated)*
- [`servicePortWithName:`](serviceportwithname_~f24f19.md) — Looks up and returns the port for the vended service that is registered under the specified name. *(deprecated)*
