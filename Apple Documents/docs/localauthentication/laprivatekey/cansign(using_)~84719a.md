---
title: "canSign(using:)"
path: /documentation/localauthentication/laprivatekey/cansign(using:)
url: https://developer.apple.com/documentation/localauthentication/laprivatekey/cansign(using:)
kind: method
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# canSign(using:)

*Instance Method*

Checks whether the algorithm you supply is valid for signing data with the key.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func canSign(using algorithm: SecKeyAlgorithm) -> Bool
```

## Parameters

- `algorithm`: A cryptographic algorithm.

## Return Value

A Boolean value that indicates whether the algorithm you supply is valid for signing data with the key.

## See Also

### Checking algorithm support

- [`canDecrypt(using:)`](candecrypt(using_)~1bd1c2.md) — Checks whether the algorithm you supply is valid for decrypting data with the key.
- [`canExchangeKeys(using:)`](canexchangekeys(using_)~fa7b91.md) — Checks whether the algorithm you supply is valid for performing key exchanges.
