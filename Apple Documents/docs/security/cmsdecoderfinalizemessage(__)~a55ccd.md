---
title: "CMSDecoderFinalizeMessage(_:)"
path: /documentation/security/cmsdecoderfinalizemessage(_:)
url: https://developer.apple.com/documentation/security/cmsdecoderfinalizemessage(_:)
kind: func
module: Security
platforms: "macOS 10.5+"
---

# CMSDecoderFinalizeMessage(_:)

*Function*

Indicates that there is no more data to decode.

**Availability:** macOS 10.5+

```swift
func CMSDecoderFinalizeMessage(_ cmsDecoder: CMSDecoder) -> OSStatus
```

## Parameters

- `cmsDecoder`: The CMSDecoder reference returned by the `CMSDecoderCreate` function.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md). Returns [`errSecUnknownFormat`](errsecunknownformat.md) upon detection of an improperly formatted CMS message.

## Discussion

When you call this function, the decoder finishes decoding the message. If the message was encrypted and this function returns a result code of `noErr`, the message was successfully decrypted. Call the [`CMSDecoderCopyContent(_:_:)`](cmsdecodercopycontent(____)~5c7342.md) function to retrieve the message content. Call the [`CMSDecoderGetNumSigners(_:_:)`](cmsdecodergetnumsigners(____)~27f802.md) function to find out if the message was signed and, if so, how many signers there were.

## See Also

### Related Documentation

- [`CMSDecoderGetNumSigners(_:_:)`](cmsdecodergetnumsigners(____)~27f802.md) — Obtains the number of signers of a message.
- [`CMSDecoderCreate(_:)`](cmsdecodercreate(__)~9737a0.md) — Creates a CMSDecoder reference.
- [`CMSDecoderCopyContent(_:_:)`](cmsdecodercopycontent(____)~5c7342.md) — Obtains the message content, if any.
