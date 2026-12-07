---
title: "Bonjour"
path: /documentation/network/bonjour
url: https://developer.apple.com/documentation/network/bonjour
kind: struct
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# Bonjour

*Structure*

A browser that discovers Bonjour services.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct Bonjour
```

## Topics

### Structures

- [`Bonjour.Endpoint`](bonjour/endpoint.md) — An endpoint for a discovered Bonjour service.

## Relationships

### Conforms To

- [`BrowserProvider`](browserprovider.md) — BrowserProviders can be used when creating NetworkBrowsers.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
