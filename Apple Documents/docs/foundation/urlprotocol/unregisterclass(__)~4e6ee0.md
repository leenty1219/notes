---
title: "unregisterClass(_:)"
path: /documentation/foundation/urlprotocol/unregisterclass(_:)
url: https://developer.apple.com/documentation/foundation/urlprotocol/unregisterclass(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# unregisterClass(_:)

*Type Method*

Unregisters the specified subclass of [`URLProtocol`](../urlprotocol.md).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func unregisterClass(_ protocolClass: AnyClass)
```

## Parameters

- `protocolClass`: The subclass of [`URLProtocol`](../urlprotocol.md) to unregister.

## Discussion

After this method is invoked, `protocolClass` is no longer consulted by the URL loading system.

## See Also

### Registering and unregistering protocol classes

- [`registerClass(_:)`](registerclass(__)~88e05f.md) — Attempts to register a subclass of [`URLProtocol`](../urlprotocol.md), making it visible to the URL loading system.
