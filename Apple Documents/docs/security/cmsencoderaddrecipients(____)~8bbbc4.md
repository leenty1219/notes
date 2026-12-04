---
title: "CMSEncoderAddRecipients(_:_:)"
path: /documentation/security/cmsencoderaddrecipients(_:_:)
url: https://developer.apple.com/documentation/security/cmsencoderaddrecipients(_:_:)
kind: func
module: Security
platforms: "macOS 10.5+"
---

# CMSEncoderAddRecipients(_:_:)

*Function*

Specifies a message is to be encrypted and specifies the recipients of the message.

**Availability:** macOS 10.5+

```swift
func CMSEncoderAddRecipients(_ cmsEncoder: CMSEncoder, _ recipientOrArray: CFTypeRef) -> OSStatus
```

## Parameters

- `cmsEncoder`: The CMSEncoder reference returned by the `CMSEncoderCreate` function.
- `recipientOrArray`: Either a single certificate containing a public encryption key for one message recipient, specified as a certificate object (type [`SecCertificate`](seccertificate.md)), or a set of certificates specified as a [`CFArray`](../corefoundation/cfarray.md) of certificate objects.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).

## Discussion

Your keychain must contain a certificate that supports encryption for each recipient. You can call this function more than once for the same message.

You can both sign and encrypt the same message; however, you cannot call both this function and the [`CMSEncoderSetHasDetachedContent(_:_:)`](cmsencodersethasdetachedcontent(____)~c1f4b6.md) function for the same message.

If you do call this function, you must call it before the first call to the [`CMSEncoderUpdateContent(_:_:_:)`](cmsencoderupdatecontent(______)~53c308.md) function.

## See Also

### Related Documentation

- [`CMSEncoderUpdateContent(_:_:_:)`](cmsencoderupdatecontent(______)~53c308.md) — Feeds content bytes into the encoder.
- [`CMSEncoderCreate(_:)`](cmsencodercreate(__)~605498.md) — Creates a CMSEncoder reference.
- [`CMSEncoderCopyRecipients(_:_:)`](cmsencodercopyrecipients(____)~6984dc.md) — Obtains the array of recipients specified with the `CMSEncoderAddRecipients` function.
- [`CMSDecoderIsContentEncrypted(_:_:)`](cmsdecoderiscontentencrypted(____)~ce1d5b.md) — Determines whether a CMS message was encrypted.
