---
title: "name"
path: /documentation/foundation/host/name
url: https://developer.apple.com/documentation/foundation/host/name
kind: property
module: Foundation
platforms: "macOS 10.0+ (deprecated 27.2)"
---

# name

*Instance Property*

Returns one of the hostnames of the receiver.

**Availability:** macOS 10.0+ (deprecated 27.2)

```swift
var name: String? { get }
```

## Return Value

One of the hostnames of the receiver. Can be either a simple hostname, such as `"sales"`, or a fully qualified domain name, such as `"sales.anycorp.com"`.

## See Also

### Getting Host Information

- [`address`](address.md) — Returns one of the network addresses of the receiver. *(deprecated)*
- [`addresses`](addresses.md) — Returns all the network addresses of the receiver. *(deprecated)*
- [`localizedName`](localizedname.md) — Returns the name used as by default when publishing `NSNetServices`. *(deprecated)*
- [`names`](names.md) — Returns all the hostnames of the receiver. *(deprecated)*
