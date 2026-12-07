---
title: "CMSDecoderSetDetachedContent(_:_:)"
path: /documentation/security/cmsdecodersetdetachedcontent(_:_:)
url: https://developer.apple.com/documentation/security/cmsdecodersetdetachedcontent(_:_:)
kind: func
module: Security
platforms: "macOS 10.5+"
---

# CMSDecoderSetDetachedContent(_:_:)

*Function*

Specifies the message’s detached content, if any.

**Availability:** macOS 10.5+

```swift
func CMSDecoderSetDetachedContent(_ cmsDecoder: CMSDecoder, _ detachedContent: CFData) -> OSStatus
```

## Parameters

- `cmsDecoder`: The CMSDecoder reference returned by the `CMSDecoderCreate` function.
- `detachedContent`: A reference to the message’s detached content.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).

## Discussion

The data of a signed CMS message can optionally be sent separately from the message. If the message’s content is detached from the message, you must call this function to tell the decoder where to find the message content.

Encrypted messages, including those that are also signed, cannot use detached content.

You can call this function either before or after decoding the message (by calling the `CMSDecoderUpdateMessage` and `CMSDecoderFinalizeMessage` functions). If a signed message has detached content, however, you must call this function before you can use the `CMSDecoderCopySignerStatus` function to ascertain the signature status.

## See Also

### Related Documentation

- [`CMSEncoderSetHasDetachedContent(_:_:)`](cmsencodersethasdetachedcontent(____)~c1f4b6.md) — Specifies whether the signed data is to be separate from the message.
- [`CMSDecoderCreate(_:)`](cmsdecodercreate(__)~9737a0.md) — Creates a CMSDecoder reference.
- [`CMSDecoderCopySignerStatus(_:_:_:_:_:_:_:)`](cmsdecodercopysignerstatus(______________)~db950e.md) — Obtains the status of a CMS message’s signature.
