---
title: "removePortForName:"
path: /documentation/foundation/nsportnameserver/removeportforname:
url: https://developer.apple.com/documentation/foundation/nsportnameserver/removeportforname:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# removePortForName:

*Instance Method*

Unregisters the port for a given name on the local host.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (BOOL) removePortForName:(NSString *) name;
```

## Parameters

- `name`: The name of the port to unregister.

## Return Value

[`true`](../../swift/true.md) if successful, otherwise [`false`](../../swift/false.md).

## Discussion

If the operation is successful, the port can no longer be looked up using the name `name`. Other applications that already have a reference to the port can continue to use it until it becomes invalid.

## See Also

### Registering Ports

- [`registerPort:name:`](registerport_name_~bc2a3e.md) — Makes a given port available on the network under a specified name. *(deprecated)*
