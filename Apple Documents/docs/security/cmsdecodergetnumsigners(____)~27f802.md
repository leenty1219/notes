---
title: "CMSDecoderGetNumSigners(_:_:)"
path: /documentation/security/cmsdecodergetnumsigners(_:_:)
url: https://developer.apple.com/documentation/security/cmsdecodergetnumsigners(_:_:)
kind: func
module: Security
platforms: "macOS 10.5+"
---

# CMSDecoderGetNumSigners(_:_:)

*Function*

Obtains the number of signers of a message.

**Availability:** macOS 10.5+

```swift
func CMSDecoderGetNumSigners(_ cmsDecoder: CMSDecoder, _ numSignersOut: UnsafeMutablePointer<Int>) -> OSStatus
```

## Parameters

- `cmsDecoder`: The CMSDecoder reference returned by the `CMSDecoderCreate` function.
- `numSignersOut`: On return, the number of signers of the message. Zero indicates that the message was not signed.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).

## Discussion

Call the `CMSDecoderCopySignerStatus` function to determine the status of a signature.

You cannot call this function until after you have called the `CMSDecoderFinalizeMessage` function.

## See Also

### Related Documentation

- [`CMSDecoderCreate(_:)`](cmsdecodercreate(__)~9737a0.md) — Creates a CMSDecoder reference.
- [`CMSDecoderFinalizeMessage(_:)`](cmsdecoderfinalizemessage(__)~a55ccd.md) — Indicates that there is no more data to decode.
