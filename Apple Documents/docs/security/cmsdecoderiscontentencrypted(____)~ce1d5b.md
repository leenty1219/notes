---
title: "CMSDecoderIsContentEncrypted(_:_:)"
path: /documentation/security/cmsdecoderiscontentencrypted(_:_:)
url: https://developer.apple.com/documentation/security/cmsdecoderiscontentencrypted(_:_:)
kind: func
module: Security
platforms: "macOS 10.5+"
---

# CMSDecoderIsContentEncrypted(_:_:)

*Function*

Determines whether a CMS message was encrypted.

**Availability:** macOS 10.5+

```swift
func CMSDecoderIsContentEncrypted(_ cmsDecoder: CMSDecoder, _ isEncryptedOut: UnsafeMutablePointer<DarwinBoolean>) -> OSStatus
```

## Parameters

- `cmsDecoder`: The CMSDecoder reference returned by the `CMSDecoderCreate` function.
- `isEncryptedOut`: Returns `TRUE` if the message was encrypted.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).

## Discussion

Note that if the message was encrypted and the decoding succeeded (`CMSDecoderFinalizeMessage` returned `noErr`), then the message was successfully decrypted. Call [`CMSDecoderCopyContent(_:_:)`](cmsdecodercopycontent(____)~5c7342.md) to retrieve the decrypted content.

You cannot call this function until after you have called the `CMSDecoderFinalizeMessage` function.

## See Also

### Related Documentation

- [`CMSDecoderCreate(_:)`](cmsdecodercreate(__)~9737a0.md) — Creates a CMSDecoder reference.
- [`CMSEncoderAddRecipients(_:_:)`](cmsencoderaddrecipients(____)~8bbbc4.md) — Specifies a message is to be encrypted and specifies the recipients of the message.
- [`CMSDecoderFinalizeMessage(_:)`](cmsdecoderfinalizemessage(__)~a55ccd.md) — Indicates that there is no more data to decode.
