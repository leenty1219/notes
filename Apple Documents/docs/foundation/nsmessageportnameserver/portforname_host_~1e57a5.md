---
title: "portForName:host:"
path: /documentation/foundation/nsmessageportnameserver/portforname:host:
url: https://developer.apple.com/documentation/foundation/nsmessageportnameserver/portforname:host:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# portForName:host:

*Instance Method*

Returns the `NSPort` object registered under a given name on the local host.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (NSPort *) portForName:(NSString *) name host:(NSString *) host;
```

## Parameters

- `name`: The port name.
- `host`: The host name. Because `NSMessagePortNameServer` is a local-only server, `host` must be the empty string or `nil`.

## Return Value

The `NSPort` object registered under a given name on the local host. Returns `nil` if a port named `name` does not exist.

## See Also

### Getting Ports By Name

- [`portForName:`](portforname_~d4d788.md) — Returns the `NSPort` object registered under a given name on the local host. *(deprecated)*
