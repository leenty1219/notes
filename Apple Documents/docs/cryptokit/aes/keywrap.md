---
title: "AES.KeyWrap"
path: /documentation/cryptokit/aes/keywrap
url: https://developer.apple.com/documentation/cryptokit/aes/keywrap
kind: enum
module: Apple CryptoKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AES.KeyWrap

*Enumeration*

An implementation of AES Key Wrapping in accordance with the IETF RFC 3394 specification.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum KeyWrap
```

## Topics

### Wrapping an AES key

- [`wrap(_:using:)`](keywrap/wrap(__using_)~dd5e6f.md) — Wraps a key using the AES wrap algorithm.

### Unwrapping an AES key

- [`unwrap(_:using:)`](keywrap/unwrap(__using_)~ce24f4.md) — Unwraps a key using the AES wrap algorithm.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
