---
title: "CMSEncoderSetHasDetachedContent(_:_:)"
path: /documentation/security/cmsencodersethasdetachedcontent(_:_:)
url: https://developer.apple.com/documentation/security/cmsencodersethasdetachedcontent(_:_:)
kind: func
module: Security
platforms: "macOS 10.5+"
---

# CMSEncoderSetHasDetachedContent(_:_:)

*Function*

Specifies whether the signed data is to be separate from the message.

**Availability:** macOS 10.5+

```swift
func CMSEncoderSetHasDetachedContent(_ cmsEncoder: CMSEncoder, _ detachedContent: Bool) -> OSStatus
```

## Parameters

- `cmsEncoder`: The CMSEncoder reference returned by the [`CMSEncoderCreate(_:)`](cmsencodercreate(__)~605498.md) function.
- `detachedContent`: `TRUE` if the message should exclude the data to be signed. Prior to calling this function, the encoder defaults to `FALSE` for this setting, indicating that the message contains the data to be signed.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).

## Discussion

A signed CMS message can optionally be sent separately from the signed data. Set `detachedContent` to `TRUE` to indicate that the signed data is to be kept separate from the message.

Encrypted messages, including those that are also signed, cannot use detached content.

If you do call this function, you must call it before the first call to the [`CMSEncoderUpdateContent(_:_:_:)`](cmsencoderupdatecontent(______)~53c308.md) function.

## See Also

### Related Documentation

- [`CMSEncoderGetHasDetachedContent(_:_:)`](cmsencodergethasdetachedcontent(____)~39eeb0.md) — Indicates whether the message is to have detached content.
- [`CMSEncoderUpdateContent(_:_:_:)`](cmsencoderupdatecontent(______)~53c308.md) — Feeds content bytes into the encoder.
- [`CMSEncoderCreate(_:)`](cmsencodercreate(__)~605498.md) — Creates a CMSEncoder reference.
- [`CMSDecoderSetDetachedContent(_:_:)`](cmsdecodersetdetachedcontent(____)~8303aa.md) — Specifies the message’s detached content, if any.
