---
title: "CMSEncoderCopySupportingCerts(_:_:)"
path: /documentation/security/cmsencodercopysupportingcerts(_:_:)
url: https://developer.apple.com/documentation/security/cmsencodercopysupportingcerts(_:_:)
kind: func
module: Security
platforms: "macOS 10.5+"
---

# CMSEncoderCopySupportingCerts(_:_:)

*Function*

Obtains the certificates added to a message with `CMSEncoderAddSupportingCerts`.

**Availability:** macOS 10.5+

```swift
func CMSEncoderCopySupportingCerts(_ cmsEncoder: CMSEncoder, _ certsOut: UnsafeMutablePointer<CFArray?>) -> OSStatus
```

## Parameters

- `cmsEncoder`: The CMSEncoder reference returned by the `CMSEncoderCreate` function.
- `certsOut`: On return, points to a CFArray of `SecCertificateRef` objects. You must use the `CFRelease` function to free this reference when you are finished using it.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).

## Discussion

A CMS message can contain arbitrary sets of certificates other than or in addition to those indicating the identity of signers. You can use this function to obtain any such certificates added with the `CMSEncoderAddSupportingCerts` function.  If `CMSEncoderAddSupportingCerts` has not been called, this function returns a `NULL` value for `certsOut`. Note that this function does not return the signing certificates, if any.

## See Also

### Related Documentation

- [`CMSEncoderCreate(_:)`](cmsencodercreate(__)~605498.md) — Creates a CMSEncoder reference.
- [`CMSEncoderAddSupportingCerts(_:_:)`](cmsencoderaddsupportingcerts(____)~25da45.md) — Adds certificates to a message.
