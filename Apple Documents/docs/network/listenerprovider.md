---
title: "ListenerProvider"
path: /documentation/network/listenerprovider
url: https://developer.apple.com/documentation/network/listenerprovider
kind: protocol
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# ListenerProvider

*Protocol*

Extensible support for configuring advertise descriptors to define the service a listener should advertise.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
protocol ListenerProvider
```

## Overview

Listeners use advertise descriptors to advertise services that can subsequently be discovered by browsers.

## Topics

### Instance Properties

- [`service`](listenerprovider/service.md)

### Type Methods

- [`bonjour(name:type:domain:txtRecord:)`](listenerprovider/bonjour(name_type_domain_txtrecord_)~9b733e.md) — Create a Bonjour service to advertise.
- [`wifiAware(_:active:)`](listenerprovider/wifiaware(__active_)~8fb354.md) — Sets a network listener to publish Wi-Fi Aware services to the selected paired devices.

## Relationships

### Conforming Types

- [`BonjourListenerProvider`](bonjourlistenerprovider.md) — Advertise a Bonjour service.
