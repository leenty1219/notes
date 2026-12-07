---
title: "ASAutoFillURLScope"
path: /documentation/authenticationservices/asautofillurlscope
url: https://developer.apple.com/documentation/authenticationservices/asautofillurlscope
kind: struct
module: Authentication Services
platforms: "iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, macOS 26.2+, visionOS 26.2+"
---

# ASAutoFillURLScope

*Structure*

This structure represents the subset of URL components supported for the AutoFill of credentials.

**Availability:** iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, macOS 26.2+, visionOS 26.2+

```swift
struct ASAutoFillURLScope
```

## Topics

### Initializers

- [`init(scheme:host:port:path:)`](asautofillurlscope/init(scheme_host_port_path_)~05f973.md) — Creates a URL components instance
- [`init(url:)`](asautofillurlscope/init(url_)~0e5440.md) — Initialize with the components of a URL.

### Instance Properties

- [`host`](asautofillurlscope/host.md) — The host subcomponent.
- [`path`](asautofillurlscope/path.md) — The path subcomponent.
- [`port`](asautofillurlscope/port.md) — The port subcomponent.
- [`scheme`](asautofillurlscope/scheme-swift.property.md) — The scheme subcomponent of the URL.
- [`url`](asautofillurlscope/url.md) — A URL created from the components.

### Enumerations

- [`ASAutoFillURLScope.Scheme`](asautofillurlscope/scheme-swift.enum.md)

## Relationships

### Conforms To

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
