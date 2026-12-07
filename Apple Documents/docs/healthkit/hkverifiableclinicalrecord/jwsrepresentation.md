---
title: "jwsRepresentation"
path: /documentation/healthkit/hkverifiableclinicalrecord/jwsrepresentation
url: https://developer.apple.com/documentation/healthkit/hkverifiableclinicalrecord/jwsrepresentation
kind: property
module: HealthKit
platforms: "iOS 15.0+ (deprecated 15.4), iPadOS 15.0+ (deprecated 15.4), Mac Catalyst 15.0+ (deprecated 15.4), macOS 13.0+, visionOS 1.0+ (deprecated 1.0)"
---

# jwsRepresentation

*Instance Property*

A raw representation of the SMART Health Card’s contents.

**Availability:** iOS 15.0+ (deprecated 15.4), iPadOS 15.0+ (deprecated 15.4), Mac Catalyst 15.0+ (deprecated 15.4), macOS 13.0+, visionOS 1.0+ (deprecated 1.0)

```swift
var jwsRepresentation: Data { get }
```

## Discussion

This property contains a JSON Web Signature (JWS) Compact Serialization of the card. The data is cryptographically signed by the issuer, and compressed.

> **Important**
>
>  To ensure that the data is authentic and that no one has tampered with it, decompress the data and then use a public key from the issuer to verify their signature.

## See Also

### Accessing the Raw Payload

- [`dataRepresentation`](datarepresentation.md) — A raw representation of the record’s data.
