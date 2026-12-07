---
title: "Bonjour.Endpoint"
path: /documentation/network/bonjour/endpoint
url: https://developer.apple.com/documentation/network/bonjour/endpoint
kind: struct
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# Bonjour.Endpoint

*Structure*

An endpoint for a discovered Bonjour service.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct Endpoint
```

## Topics

### Operators

- [`==(_:_:)`](endpoint/==(____)~01cdb1.md) — Compare two endpoints for equality.

### Instance Properties

- [`description`](endpoint/description.md) — A description of this endpoint to be used for logging and debugging purposes.
- [`domain`](endpoint/domain.md) — The Bonjour domain of the endpoint.
- [`id`](endpoint/id.md) — A unique identifer for the endpoint.
- [`name`](endpoint/name.md) — The Bonjour name of the endpoint.
- [`nwEndpoint`](endpoint/nwendpoint.md) — The NWEndpoint to use when connecting to this result.
- [`result`](endpoint/result.md) — A snapshot of the endpoint at some point in time on the network.
- [`txtRecord`](endpoint/txtrecord.md) — TXT records provide additional information about an endpoint during advertisement or discovery.
- [`type`](endpoint/type.md) — The Bonjour type of the endpoint.

## Relationships

### Conforms To

- [`Connectable`](../connectable.md) — Describes types that can be used to make NetworkConnections.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Identifiable`](../../swift/identifiable.md) — A class of types whose instances hold the value of an entity with stable identity.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
