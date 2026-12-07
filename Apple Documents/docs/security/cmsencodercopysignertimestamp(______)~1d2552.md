---
title: "CMSEncoderCopySignerTimestamp(_:_:_:)"
path: /documentation/security/cmsencodercopysignertimestamp(_:_:_:)
url: https://developer.apple.com/documentation/security/cmsencodercopysignertimestamp(_:_:_:)
kind: func
module: Security
platforms: "macOS 10.8+"
---

# CMSEncoderCopySignerTimestamp(_:_:_:)

*Function*

Returns the timestamp of a signer of a CMS message, if present.

**Availability:** macOS 10.8+

```swift
func CMSEncoderCopySignerTimestamp(_ cmsEncoder: CMSEncoder, _ signerIndex: Int, _ timestamp: UnsafeMutablePointer<CFAbsoluteTime>) -> OSStatus
```

## Parameters

- `cmsEncoder`: A CMSEncoder reference returned by the `CMSEncoderCreate` function.
- `signerIndex`: A number indicating which signer to examine. Signer index numbers start with 0. Use the [`CMSDecoderGetNumSigners(_:_:)`](cmsdecodergetnumsigners(____)~27f802.md) function to determine the total number of signers for a message.
- `timestamp`: The address of an absolute time value where the result should be stored.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md). Typically, this function returns [`errSecParam`](errsecparam.md) if the CMS message was not signed or if `signerIndex` is out of bounds.

## Discussion

This timestamp is an authenticated timestamp provided by a time stamping authority.

You must call [`CMSDecoderFinalizeMessage(_:)`](cmsdecoderfinalizemessage(__)~a55ccd.md) before you call this function.
