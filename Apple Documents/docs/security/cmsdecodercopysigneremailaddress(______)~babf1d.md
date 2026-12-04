---
title: "CMSDecoderCopySignerEmailAddress(_:_:_:)"
path: /documentation/security/cmsdecodercopysigneremailaddress(_:_:_:)
url: https://developer.apple.com/documentation/security/cmsdecodercopysigneremailaddress(_:_:_:)
kind: func
module: Security
platforms: "macOS 10.5+"
---

# CMSDecoderCopySignerEmailAddress(_:_:_:)

*Function*

Obtains the email address of the specified signer of a CMS message.

**Availability:** macOS 10.5+

```swift
func CMSDecoderCopySignerEmailAddress(_ cmsDecoder: CMSDecoder, _ signerIndex: Int, _ signerEmailAddressOut: UnsafeMutablePointer<CFString?>) -> OSStatus
```

## Parameters

- `cmsDecoder`: The CMSDecoder reference returned by the `CMSDecoderCreate` function.
- `signerIndex`: A number indicating which signer’s email address to return. Signer index numbers start with 0. Use the [`CMSDecoderGetNumSigners(_:_:)`](cmsdecodergetnumsigners(____)~27f802.md) function to determine the total number of signers for a message.
- `signerEmailAddressOut`: On return, points to the email address of the specified signer.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md). Returns [`errSecParam`](errsecparam.md) if the CMS message was not signed or if `signerIndex` is greater than the number of signers of the message minus one (`signerIndex > (numSigners – 1)`).

## Discussion

You cannot call this function until after you have called the [`CMSDecoderFinalizeMessage(_:)`](cmsdecoderfinalizemessage(__)~a55ccd.md) function.

## See Also

### Related Documentation

- [`CMSDecoderCreate(_:)`](cmsdecodercreate(__)~9737a0.md) — Creates a CMSDecoder reference.
- [`CMSDecoderFinalizeMessage(_:)`](cmsdecoderfinalizemessage(__)~a55ccd.md) — Indicates that there is no more data to decode.
