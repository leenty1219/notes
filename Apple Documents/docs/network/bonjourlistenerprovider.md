---
title: "BonjourListenerProvider"
path: /documentation/network/bonjourlistenerprovider
url: https://developer.apple.com/documentation/network/bonjourlistenerprovider
kind: struct
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# BonjourListenerProvider

*Structure*

Advertise a Bonjour service.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct BonjourListenerProvider
```

## Topics

### Initializers

- [`init(name:type:domain:txtRecord:)`](bonjourlistenerprovider/init(name_type_domain_txtrecord_)~8220df.md) — Create a Bonjour service to advertise.

### Instance Properties

- [`service`](bonjourlistenerprovider/service.md) — The service advertised by the listener.

## Relationships

### Conforms To

- [`ListenerProvider`](listenerprovider.md) — Extensible support for configuring advertise descriptors to define the service a listener should advertise.
