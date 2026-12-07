---
title: "canVerify(using:)"
path: /documentation/localauthentication/lapublickey/canverify(using:)
url: https://developer.apple.com/documentation/localauthentication/lapublickey/canverify(using:)
kind: method
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# canVerify(using:)

*Instance Method*

Checks whether the algorithm you supply is valid for verifying signatures with the key.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func canVerify(using algorithm: SecKeyAlgorithm) -> Bool
```

## Parameters

- `algorithm`: A cryptographic algorithm.

## Return Value

A Boolean value that indicates whether the algorithm you supply is valid for verifying signatures with the key.

## See Also

### Checking algorithm support

- [`canEncrypt(using:)`](canencrypt(using_)~9d2a6c.md) — Checks whether the algorithm you supply is valid for encrypting data with the key.
