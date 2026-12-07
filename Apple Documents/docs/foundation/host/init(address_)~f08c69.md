---
title: "init(address:)"
path: /documentation/foundation/host/init(address:)
url: https://developer.apple.com/documentation/foundation/host/init(address:)
kind: init
module: Foundation
platforms: "macOS 10.0+ (deprecated 27.2)"
---

# init(address:)

*Initializer*

Returns the `NSHost` with the Internet address `address`.

**Availability:** macOS 10.0+ (deprecated 27.2)

```swift
convenience init(address: String)
```

## Parameters

- `address`: Network address to look up. For example, `"127.0.0.1"` or `"fe80::1"`.

## Return Value

The host for `address`.

## See Also

### Creating Hosts

- [`current()`](current().md) — Returns an `NSHost` object representing the host the process is running on. *(deprecated)*
- [`init(name:)`](init(name_)~532708.md) — Returns a host with a specific name. *(deprecated)*
