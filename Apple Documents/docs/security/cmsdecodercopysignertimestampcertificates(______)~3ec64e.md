---
title: "CMSDecoderCopySignerTimestampCertificates(_:_:_:)"
path: /documentation/security/cmsdecodercopysignertimestampcertificates(_:_:_:)
url: https://developer.apple.com/documentation/security/cmsdecodercopysignertimestampcertificates(_:_:_:)
kind: func
module: Security
platforms: "macOS 10.8+"
---

# CMSDecoderCopySignerTimestampCertificates(_:_:_:)

*Function*

Returns an array containing the certificates from a timestamp response.

**Availability:** macOS 10.8+

```swift
func CMSDecoderCopySignerTimestampCertificates(_ cmsDecoder: CMSDecoder, _ signerIndex: Int, _ certificateRefs: UnsafeMutablePointer<CFArray?>) -> OSStatus
```

## Parameters

- `cmsDecoder`: A CMSDecoder reference returned by the `CMSDecoderCreate` function.
- `signerIndex`: A number indicating which signer to examine. Signer index numbers start with 0. Use the [`CMSDecoderGetNumSigners(_:_:)`](cmsdecodergetnumsigners(____)~27f802.md) function to determine the total number of signers for a message.
- `certificateRefs`: The address of a Core Foundation array reference where the resulting array should be stored.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md). Typically, this function returns [`errSecParam`](errsecparam.md) if the CMS message was not signed or `signerIndex` is out of bounds, and returns [`errSecItemNotFound`](errsecitemnotfound.md) if no certificates were found.

## Discussion

The signature must contain an authenticated timestamp provided by a time stamping authority. Elements of the returned array are of type `SecCertificateRef`. The caller is responsible for releasing the returned array by calling `CFRelease`.

You must call [`CMSDecoderFinalizeMessage(_:)`](cmsdecoderfinalizemessage(__)~a55ccd.md) before you call this function.
