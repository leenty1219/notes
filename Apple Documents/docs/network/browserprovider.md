---
title: "BrowserProvider"
path: /documentation/network/browserprovider
url: https://developer.apple.com/documentation/network/browserprovider
kind: protocol
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# BrowserProvider

*Protocol*

BrowserProviders can be used when creating NetworkBrowsers.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
protocol BrowserProvider : Sendable
```

## Topics

### Associated Types

- [`Endpoint`](browserprovider/endpoint.md)

### Type Methods

- [`bonjour(_:domain:includeTxtRecord:)`](browserprovider/bonjour(__domain_includetxtrecord_)~2f4c19.md) — Create a Bonjour browser provider used to browse for Bonjour services.
- [`wifiAware(_:active:)`](browserprovider/wifiaware(__active_)~8fb354.md) — Setup a `NetworkBrowser` to subscribe to Wi-Fi Aware services on selected, paired devices.

## Relationships

### Inherits From

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`Bonjour`](bonjour.md) — A browser that discovers Bonjour services.
