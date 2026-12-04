---
title: "CMSDecoderCopyAllCerts(_:_:)"
path: /documentation/security/cmsdecodercopyallcerts(_:_:)
url: https://developer.apple.com/documentation/security/cmsdecodercopyallcerts(_:_:)
kind: func
module: Security
platforms: "macOS 10.5+"
---

# CMSDecoderCopyAllCerts(_:_:)

*Function*

Obtains an array of all of the certificates in a message.

**Availability:** macOS 10.5+

```swift
func CMSDecoderCopyAllCerts(_ cmsDecoder: CMSDecoder, _ certsOut: UnsafeMutablePointer<CFArray?>) -> OSStatus
```

## Parameters

- `cmsDecoder`: The CMSDecoder reference returned by the `CMSDecoderCreate` function.
- `certsOut`: On return, points to an array of `SecCertificateRef` objects. Returns `NULL` if the message does not contain any certificates (the message was encrypted but not signed); this is not considered an error. You must use the `CFRelease` function to free this reference when you are finished using it.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).

## Discussion

A CMS message can contain arbitrary sets of certificates other than or in addition to those indicating the identity of signers. You can use this function to retrieve such certificates from a message. If the message was signed, it contains signer certificates. You can use the [`CMSDecoderGetNumSigners(_:_:)`](cmsdecodergetnumsigners(____)~27f802.md) and [`CMSDecoderCopySignerCert(_:_:_:)`](cmsdecodercopysignercert(______)~5af843.md) functions to retrieve the certificates for a specific signer.

You cannot call this function until after you have called the [`CMSDecoderFinalizeMessage(_:)`](cmsdecoderfinalizemessage(__)~a55ccd.md) function.

## See Also

### Related Documentation

- [`CMSDecoderCopySignerCert(_:_:_:)`](cmsdecodercopysignercert(______)~5af843.md) — Obtains the certificate of the specified signer of a CMS message.
- [`CMSEncoderAddSupportingCerts(_:_:)`](cmsencoderaddsupportingcerts(____)~25da45.md) — Adds certificates to a message.
- [`CMSDecoderGetNumSigners(_:_:)`](cmsdecodergetnumsigners(____)~27f802.md) — Obtains the number of signers of a message.
- [`CMSDecoderCreate(_:)`](cmsdecodercreate(__)~9737a0.md) — Creates a CMSDecoder reference.
- [`CMSDecoderFinalizeMessage(_:)`](cmsdecoderfinalizemessage(__)~a55ccd.md) — Indicates that there is no more data to decode.
