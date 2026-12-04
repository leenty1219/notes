---
title: "current()"
path: /documentation/foundation/host/current()
url: https://developer.apple.com/documentation/foundation/host/current()
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 27.2)"
---

# current()

*Type Method*

Returns an `NSHost` object representing the host the process is running on.

**Availability:** macOS 10.0+ (deprecated 27.2)

```swift
class func current() -> Self
```

## Return Value

`NSHost` object for the process’s host.

## Discussion

This method executes synchronously. The execution time of this method can be highly variable, depending on the local network configuration, and may block for several seconds if the network is unreachable. To avoid blocking execution on the main thread, you should call this method in an [`Operation`](../operation.md) or *Grand Central Dispatch* block that executes asynchronously in the background.

## See Also

### Creating Hosts

- [`init(address:)`](init(address_)~f08c69.md) — Returns the `NSHost` with the Internet address `address`. *(deprecated)*
- [`init(name:)`](init(name_)~532708.md) — Returns a host with a specific name. *(deprecated)*
