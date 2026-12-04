---
title: "CMSEncoderCopySigners(_:_:)"
path: /documentation/security/cmsencodercopysigners(_:_:)
url: https://developer.apple.com/documentation/security/cmsencodercopysigners(_:_:)
kind: func
module: Security
platforms: "macOS 10.5+"
---

# CMSEncoderCopySigners(_:_:)

*Function*

Obtains the array of signers specified with the `CMSEncoderAddSigners` function.

**Availability:** macOS 10.5+

```swift
func CMSEncoderCopySigners(_ cmsEncoder: CMSEncoder, _ signersOut: UnsafeMutablePointer<CFArray?>) -> OSStatus
```

## Parameters

- `cmsEncoder`: The CMSEncoder reference returned by the [`CMSEncoderCreate(_:)`](cmsencodercreate(__)~605498.md) function.
- `signersOut`: On return, points to an array of identity objects of type [`SecIdentity`](secidentity.md) of the signers of the message. If the [`CMSEncoderAddSigners(_:_:)`](cmsencoderaddsigners(____)~9176ad.md) function has not been called for this message, this function returns a `NULL` array. You must use the [`CFRelease`](../corefoundation/cfrelease.md) function to free this reference when you are finished using it.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).

## See Also

### Related Documentation

- [`CMSEncoderCreate(_:)`](cmsencodercreate(__)~605498.md) — Creates a CMSEncoder reference.
- [`CMSEncoderAddSigners(_:_:)`](cmsencoderaddsigners(____)~9176ad.md) — Specifies signers of the message.
