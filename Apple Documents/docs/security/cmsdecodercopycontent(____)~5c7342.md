---
title: "CMSDecoderCopyContent(_:_:)"
path: /documentation/security/cmsdecodercopycontent(_:_:)
url: https://developer.apple.com/documentation/security/cmsdecodercopycontent(_:_:)
kind: func
module: Security
platforms: "macOS 10.5+"
---

# CMSDecoderCopyContent(_:_:)

*Function*

Obtains the message content, if any.

**Availability:** macOS 10.5+

```swift
func CMSDecoderCopyContent(_ cmsDecoder: CMSDecoder, _ contentOut: UnsafeMutablePointer<CFData?>) -> OSStatus
```

## Parameters

- `cmsDecoder`: The CMSDecoder reference returned by the `CMSDecoderCreate` function.
- `contentOut`: On return, points to the message’s content. Returns `NULL` if the content is detached. You must use the `CFRelease` function to free this reference when you are finished using it.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).

## Discussion

If the message has detached content, you are responsible for retrieving the content. In that case, you use the [`CMSDecoderSetDetachedContent(_:_:)`](cmsdecodersetdetachedcontent(____)~8303aa.md) function to tell the decoder the location of the content.

You cannot call this function until after you have called the `CMSDecoderFinalizeMessage` function.

## See Also

### Related Documentation

- [`CMSEncoderSetHasDetachedContent(_:_:)`](cmsencodersethasdetachedcontent(____)~c1f4b6.md) — Specifies whether the signed data is to be separate from the message.
- [`CMSDecoderSetDetachedContent(_:_:)`](cmsdecodersetdetachedcontent(____)~8303aa.md) — Specifies the message’s detached content, if any.
- [`CMSDecoderCreate(_:)`](cmsdecodercreate(__)~9737a0.md) — Creates a CMSDecoder reference.
- [`CMSDecoderFinalizeMessage(_:)`](cmsdecoderfinalizemessage(__)~a55ccd.md) — Indicates that there is no more data to decode.
