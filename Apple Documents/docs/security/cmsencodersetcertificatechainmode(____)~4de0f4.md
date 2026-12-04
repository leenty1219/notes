---
title: "CMSEncoderSetCertificateChainMode(_:_:)"
path: /documentation/security/cmsencodersetcertificatechainmode(_:_:)
url: https://developer.apple.com/documentation/security/cmsencodersetcertificatechainmode(_:_:)
kind: func
module: Security
platforms: "macOS 10.5+"
---

# CMSEncoderSetCertificateChainMode(_:_:)

*Function*

Specifies which certificates to include in a signed CMS message.

**Availability:** macOS 10.5+

```swift
func CMSEncoderSetCertificateChainMode(_ cmsEncoder: CMSEncoder, _ chainMode: CMSCertificateChainMode) -> OSStatus
```

## Parameters

- `cmsEncoder`: The CMSEncoder reference returned by the `CMSEncoderCreate` function.
- `chainMode`: A constant that indicates which certificate or certificates to include in the message. See [`CMSCertificateChainMode`](cmscertificatechainmode.md).

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).

## Discussion

This function is used only for signed messages and is optional. If you don’t call this function, the default, `kCMSCertificateChain`, is used. In this case the message includes the signer certificate plus all certificates needed to verify the signer certificate, up to but not including the root  certificate.

If you do call this function, you must call it before the first call to the `CMSEncoderUpdateContent` function.

## See Also

### Related Documentation

- [`CMSEncoderUpdateContent(_:_:_:)`](cmsencoderupdatecontent(______)~53c308.md) — Feeds content bytes into the encoder.
- [`CMSEncoderGetCertificateChainMode(_:_:)`](cmsencodergetcertificatechainmode(____)~e43bdb.md) — Obtains a constant that indicates which certificates are to be included in a signed CMS message.
- [`CMSEncoderCreate(_:)`](cmsencodercreate(__)~605498.md) — Creates a CMSEncoder reference.
