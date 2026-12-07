---
title: "canDecrypt(using:)"
path: /documentation/localauthentication/laprivatekey/candecrypt(using:)
url: https://developer.apple.com/documentation/localauthentication/laprivatekey/candecrypt(using:)
kind: method
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# canDecrypt(using:)

*Instance Method*

Checks whether the algorithm you supply is valid for decrypting data with the key.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func canDecrypt(using algorithm: SecKeyAlgorithm) -> Bool
```

## Parameters

- `algorithm`: A cryptographic algorithm.

## Return Value

A Boolean value that indicates whether the algorithm you supply is valid for decrypting data with the key.

## See Also

### Checking algorithm support

- [`canExchangeKeys(using:)`](canexchangekeys(using_)~fa7b91.md) — Checks whether the algorithm you supply is valid for performing key exchanges.
- [`canSign(using:)`](cansign(using_)~84719a.md) — Checks whether the algorithm you supply is valid for signing data with the key.
