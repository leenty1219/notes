---
title: "CMSDecoderCreate(_:)"
path: /documentation/security/cmsdecodercreate(_:)
url: https://developer.apple.com/documentation/security/cmsdecodercreate(_:)
kind: func
module: Security
platforms: "macOS 10.5+"
---

# CMSDecoderCreate(_:)

*Function*

Creates a CMSDecoder reference.

**Availability:** macOS 10.5+

```swift
func CMSDecoderCreate(_ cmsDecoderOut: UnsafeMutablePointer<CMSDecoder?>) -> OSStatus
```

## Parameters

- `cmsDecoderOut`: On return, points to a CMSDecoder reference. You must use the `CFRelease` function to free this reference when you are finished using it.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).

## Discussion

This is the first function in a sequence of decoder functions that you call to get information from a CMS message. The other functions in the sequence require you to pass in the CMSDecoder reference returned by this function. The next function in the sequence is `CMSDecoderUpdateMessage`.

## See Also

### Related Documentation

- [`CMSDecoderUpdateMessage(_:_:_:)`](cmsdecoderupdatemessage(______)~ad6870.md) — Feeds raw bytes of the message to be decoded into the decoder.
