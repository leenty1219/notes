---
title: "portForName:"
path: /documentation/foundation/nsmessageportnameserver/portforname:
url: https://developer.apple.com/documentation/foundation/nsmessageportnameserver/portforname:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# portForName:

*Instance Method*

Returns the `NSPort` object registered under a given name on the local host.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (NSPort *) portForName:(NSString *) name;
```

## Parameters

- `name`: The port name.

## Return Value

The NSPort registered under `portName` on the local host Returns `nil` if a port named `portName` does not exist.

## See Also

### Getting Ports By Name

- [`portForName:host:`](portforname_host_~1e57a5.md) — Returns the `NSPort` object registered under a given name on the local host. *(deprecated)*
