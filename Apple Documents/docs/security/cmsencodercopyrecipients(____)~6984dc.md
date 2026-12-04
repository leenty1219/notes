---
title: "CMSEncoderCopyRecipients(_:_:)"
path: /documentation/security/cmsencodercopyrecipients(_:_:)
url: https://developer.apple.com/documentation/security/cmsencodercopyrecipients(_:_:)
kind: func
module: Security
platforms: "macOS 10.5+"
---

# CMSEncoderCopyRecipients(_:_:)

*Function*

Obtains the array of recipients specified with the `CMSEncoderAddRecipients` function.

**Availability:** macOS 10.5+

```swift
func CMSEncoderCopyRecipients(_ cmsEncoder: CMSEncoder, _ recipientsOut: UnsafeMutablePointer<CFArray?>) -> OSStatus
```

## Parameters

- `cmsEncoder`: The CMSEncoder reference returned by the [`CMSEncoderCreate(_:)`](cmsencodercreate(__)~605498.md) function.
- `recipientsOut`: On return, points to an array of certificate objects of type [`SecCertificate`](seccertificate.md) of the recipients of the message. If the [`CMSEncoderAddRecipients(_:_:)`](cmsencoderaddrecipients(____)~8bbbc4.md) function has not been called for this message, this function returns a `NULL` array. You must use the [`CFRelease`](../corefoundation/cfrelease.md) function to free this reference when you are finished using it.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).

## See Also

### Related Documentation

- [`CMSEncoderCreate(_:)`](cmsencodercreate(__)~605498.md) — Creates a CMSEncoder reference.
- [`CMSEncoderAddRecipients(_:_:)`](cmsencoderaddrecipients(____)~8bbbc4.md) — Specifies a message is to be encrypted and specifies the recipients of the message.
