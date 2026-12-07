---
title: "init(name:)"
path: /documentation/foundation/host/init(name:)
url: https://developer.apple.com/documentation/foundation/host/init(name:)
kind: init
module: Foundation
platforms: "macOS 10.0+ (deprecated 27.2)"
---

# init(name:)

*Initializer*

Returns a host with a specific name.

**Availability:** macOS 10.0+ (deprecated 27.2)

```swift
convenience init(name: String?)
```

## Parameters

- `name`: Name of the host to look up. Can be either a simple hostname, such as `"sales"`, or a fully qualified domain name, such as `"sales.anycorp.com"`.

## Return Value

The host named `hostname`.

## See Also

### Creating Hosts

- [`current()`](current().md) — Returns an `NSHost` object representing the host the process is running on. *(deprecated)*
- [`init(address:)`](init(address_)~f08c69.md) — Returns the `NSHost` with the Internet address `address`. *(deprecated)*
