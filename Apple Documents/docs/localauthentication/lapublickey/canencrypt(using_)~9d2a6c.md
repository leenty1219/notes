---
title: "canEncrypt(using:)"
path: /documentation/localauthentication/lapublickey/canencrypt(using:)
url: https://developer.apple.com/documentation/localauthentication/lapublickey/canencrypt(using:)
kind: method
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# canEncrypt(using:)

*Instance Method*

Checks whether the algorithm you supply is valid for encrypting data with the key.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func canEncrypt(using algorithm: SecKeyAlgorithm) -> Bool
```

## Parameters

- `algorithm`: A cryptographic algorithm.

## Return Value

A Boolean value that indicates whether the algorithm you supply is valid for encrypting data with the key.

## See Also

### Checking algorithm support

- [`canVerify(using:)`](canverify(using_)~3dce07.md) — Checks whether the algorithm you supply is valid for verifying signatures with the key.
