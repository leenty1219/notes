---
title: "removePortForName:"
path: /documentation/foundation/nssocketportnameserver/removeportforname:
url: https://developer.apple.com/documentation/foundation/nssocketportnameserver/removeportforname:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.13)"
---

# removePortForName:

*Instance Method*

Unregisters the port for a given name on the local host.

**Availability:** macOS 10.0+ (deprecated 10.13)

```occ
- (BOOL) removePortForName:(NSString *) name;
```

## Parameters

- `name`: The name of the port to unregister.

## Return Value

[`true`](../../swift/true.md) if successful, otherwise [`false`](../../swift/false.md).

## Discussion

If the operation is successful, the port can no longer be looked up using the name `portName`. Other applications that already have a reference to the port can continue to use it until it becomes invalid.

## See Also

### Registering and Removing Ports

- [`registerPort:name:`](registerport_name_~bc2a3e.md) — Registers a given port as a network service with the specified name in the local domain. *(deprecated)*
- [`registerPort:name:nameServerPortNumber:`](registerport_name_nameserverportnumber_~850a3d.md) — Registers a given port as a network service with the specified name in the local domain. *(deprecated)*
