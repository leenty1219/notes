---
title: "CMSEncoderAddSigners(_:_:)"
path: /documentation/security/cmsencoderaddsigners(_:_:)
url: https://developer.apple.com/documentation/security/cmsencoderaddsigners(_:_:)
kind: func
module: Security
platforms: "macOS 10.5+"
---

# CMSEncoderAddSigners(_:_:)

*Function*

Specifies signers of the message.

**Availability:** macOS 10.5+

```swift
func CMSEncoderAddSigners(_ cmsEncoder: CMSEncoder, _ signerOrArray: CFTypeRef) -> OSStatus
```

## Parameters

- `cmsEncoder`: The CMSEncoder reference returned by the `CMSEncoderCreate` function.
- `signerOrArray`: The identity object for the identity of one signer, specified as type `SecIdentityRef`, or a `CFArray` of identity objects of type`SecIdentityRef`.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).

## Discussion

Call this function only if the message is to be signed. You can call this function more than once for the same message.

If you do call this function, you must call it before the first call to the [`CMSEncoderUpdateContent(_:_:_:)`](cmsencoderupdatecontent(______)~53c308.md) function.

## See Also

### Related Documentation

- [`CMSEncoderUpdateContent(_:_:_:)`](cmsencoderupdatecontent(______)~53c308.md) — Feeds content bytes into the encoder.
- [`CMSEncoderCopySigners(_:_:)`](cmsencodercopysigners(____)~0b860a.md) — Obtains the array of signers specified with the `CMSEncoderAddSigners` function.
- [`CMSEncoderCreate(_:)`](cmsencodercreate(__)~605498.md) — Creates a CMSEncoder reference.
- [`CMSDecoderCopySignerStatus(_:_:_:_:_:_:_:)`](cmsdecodercopysignerstatus(______________)~db950e.md) — Obtains the status of a CMS message’s signature.
