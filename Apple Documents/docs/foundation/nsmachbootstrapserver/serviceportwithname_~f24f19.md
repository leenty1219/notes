---
title: "servicePortWithName:"
path: /documentation/foundation/nsmachbootstrapserver/serviceportwithname:
url: https://developer.apple.com/documentation/foundation/nsmachbootstrapserver/serviceportwithname:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.13)"
---

# servicePortWithName:

*Instance Method*

Looks up and returns the port for the vended service that is registered under the specified name.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.13)

```occ
- (NSPort *) servicePortWithName:(NSString *) name;
```

## Parameters

- `name`: The name of the vended service.

## Return Value

The port associated with `name`. Returns `nil` if no such port exists.

## See Also

### Looking up Ports

- [`portForName:`](portforname_~d4d788.md) — Looks up and returns the port registered under the specified name on the local host. *(deprecated)*
- [`portForName:host:`](portforname_host_~1e57a5.md) — Looks up and returns the port registered under the specified name. *(deprecated)*
