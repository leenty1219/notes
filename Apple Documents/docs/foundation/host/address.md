---
title: "address"
path: /documentation/foundation/host/address
url: https://developer.apple.com/documentation/foundation/host/address
kind: property
module: Foundation
platforms: "macOS 10.0+ (deprecated 27.2)"
---

# address

*Instance Property*

Returns one of the network addresses of the receiver.

**Availability:** macOS 10.0+ (deprecated 27.2)

```swift
var address: String? { get }
```

## Return Value

One of the network address for the receiver. For example, `"192.42.172.1"` or `"fe80::1"`.

## See Also

### Getting Host Information

- [`addresses`](addresses.md) — Returns all the network addresses of the receiver. *(deprecated)*
- [`name`](name.md) — Returns one of the hostnames of the receiver. *(deprecated)*
- [`localizedName`](localizedname.md) — Returns the name used as by default when publishing `NSNetServices`. *(deprecated)*
- [`names`](names.md) — Returns all the hostnames of the receiver. *(deprecated)*
