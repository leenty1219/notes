---
title: "NetworkListener.ServiceRegistrationChange"
path: /documentation/network/networklistener/serviceregistrationchange
url: https://developer.apple.com/documentation/network/networklistener/serviceregistrationchange
kind: enum
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NetworkListener.ServiceRegistrationChange

*Enumeration*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum ServiceRegistrationChange
```

## Topics

### Enumeration Cases

- [`NetworkListener.ServiceRegistrationChange.add(_:)`](serviceregistrationchange/add(__)~29d7c7.md) — An event when a Bonjour service has been registered, with the endpoint being advertised
- [`NetworkListener.ServiceRegistrationChange.remove(_:)`](serviceregistrationchange/remove(__)~429b14.md) — An event when a Bonjour service has been unregistered, with the endpoint being removed

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
