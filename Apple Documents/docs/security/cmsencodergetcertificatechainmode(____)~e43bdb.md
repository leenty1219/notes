---
title: "CMSEncoderGetCertificateChainMode(_:_:)"
path: /documentation/security/cmsencodergetcertificatechainmode(_:_:)
url: https://developer.apple.com/documentation/security/cmsencodergetcertificatechainmode(_:_:)
kind: func
module: Security
platforms: "macOS 10.5+"
---

# CMSEncoderGetCertificateChainMode(_:_:)

*Function*

Obtains a constant that indicates which certificates are to be included in a signed CMS message.

**Availability:** macOS 10.5+

```swift
func CMSEncoderGetCertificateChainMode(_ cmsEncoder: CMSEncoder, _ chainModeOut: UnsafeMutablePointer<CMSCertificateChainMode>) -> OSStatus
```

## Parameters

- `cmsEncoder`: The CMSEncoder reference returned by the `CMSEncoderCreate` function.
- `chainModeOut`: On return, a constant that indicates which certificate or certificates are to be included in the message. See [`CMSCertificateChainMode`](cmscertificatechainmode.md).

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).

## See Also

### Related Documentation

- [`CMSEncoderCreate(_:)`](cmsencodercreate(__)~605498.md) — Creates a CMSEncoder reference.
