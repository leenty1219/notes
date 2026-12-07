---
title: "registerClass(_:)"
path: /documentation/foundation/urlprotocol/registerclass(_:)
url: https://developer.apple.com/documentation/foundation/urlprotocol/registerclass(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# registerClass(_:)

*Type Method*

Attempts to register a subclass of [`URLProtocol`](../urlprotocol.md), making it visible to the URL loading system.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func registerClass(_ protocolClass: AnyClass) -> Bool
```

## Parameters

- `protocolClass`: The subclass to register.

## Return Value

[`true`](../../swift/true.md) if the registration is successful, [`false`](../../swift/false.md) otherwise. The only failure condition is if `protocolClass` is not a subclass of [`URLProtocol`](../urlprotocol.md).

## Discussion

Register any custom [`URLProtocol`](../urlprotocol.md) subclasses prior to making URL requests. When the URL loading system begins to load a request, it tries to initialize each registered protocol class with the specified request. The first [`URLProtocol`](../urlprotocol.md) subclass to return [`true`](../../swift/true.md) when sent a [`canInit(with:)`](caninit(with_)-76brg~e9973b.md) message is used to load the request. There is no guarantee that all registered protocol classes will be consulted.

Classes are consulted in the reverse order of their registration. A similar design governs the process to create the canonical form of a request with [`canonicalRequest(for:)`](canonicalrequest(for_)~1e6bc8.md).

## See Also

### Registering and unregistering protocol classes

- [`unregisterClass(_:)`](unregisterclass(__)~4e6ee0.md) — Unregisters the specified subclass of [`URLProtocol`](../urlprotocol.md).
