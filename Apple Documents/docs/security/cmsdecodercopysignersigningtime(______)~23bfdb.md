---
title: "CMSDecoderCopySignerSigningTime(_:_:_:)"
path: /documentation/security/cmsdecodercopysignersigningtime(_:_:_:)
url: https://developer.apple.com/documentation/security/cmsdecodercopysignersigningtime(_:_:_:)
kind: func
module: Security
platforms: "macOS 10.8+"
---

# CMSDecoderCopySignerSigningTime(_:_:_:)

*Function*

Obtains the signing time of a CMS message, if present.

**Availability:** macOS 10.8+

```swift
func CMSDecoderCopySignerSigningTime(_ cmsDecoder: CMSDecoder, _ signerIndex: Int, _ signingTime: UnsafeMutablePointer<CFAbsoluteTime>) -> OSStatus
```

## Parameters

- `cmsDecoder`: A CMSDecoder reference returned by the `CMSDecoderCreate` function.
- `signerIndex`: A number indicating which signer to examine. Signer index numbers start with 0. Use the [`CMSDecoderGetNumSigners(_:_:)`](cmsdecodergetnumsigners(____)~27f802.md) function to determine the total number of signers for a message.
- `signingTime`: The address of an absolute time value where the result should be stored.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md). Typically, this function returns [`errSecParam`](errsecparam.md) if the CMS message was not signed or if `signerIndex` is out of bounds.

## Discussion

The timestamp is an unauthenticated time, although it is part of the signed attributes of the message.

You must call [`CMSDecoderFinalizeMessage(_:)`](cmsdecoderfinalizemessage(__)~a55ccd.md) before you call this function.
