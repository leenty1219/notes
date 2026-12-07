---
title: "CMSEncoderSetSignerAlgorithm(_:_:)"
path: /documentation/security/cmsencodersetsigneralgorithm(_:_:)
url: https://developer.apple.com/documentation/security/cmsencodersetsigneralgorithm(_:_:)
kind: func
module: Security
platforms: "macOS 10.11+"
---

# CMSEncoderSetSignerAlgorithm(_:_:)

*Function*

Sets the digest algorithm to use for the signer.

**Availability:** macOS 10.11+

```swift
func CMSEncoderSetSignerAlgorithm(_ cmsEncoder: CMSEncoder, _ digestAlgorithm: CFString) -> OSStatus
```

## Parameters

- `cmsEncoder`: The CMSEncoder reference returned by the [`CMSEncoderCreate(_:)`](cmsencodercreate(__)~605498.md) function.
- `digestAlgorithm`: A string representing the digest algorithm to use.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).
