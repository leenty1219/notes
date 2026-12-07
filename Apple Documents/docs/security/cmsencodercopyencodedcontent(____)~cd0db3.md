---
title: "CMSEncoderCopyEncodedContent(_:_:)"
path: /documentation/security/cmsencodercopyencodedcontent(_:_:)
url: https://developer.apple.com/documentation/security/cmsencodercopyencodedcontent(_:_:)
kind: func
module: Security
platforms: "macOS 10.5+"
---

# CMSEncoderCopyEncodedContent(_:_:)

*Function*

Finishes encoding the message and obtains the encoded result.

**Availability:** macOS 10.5+

```swift
func CMSEncoderCopyEncodedContent(_ cmsEncoder: CMSEncoder, _ encodedContentOut: UnsafeMutablePointer<CFData?>) -> OSStatus
```

## Parameters

- `cmsEncoder`: The CMSEncoder reference returned by the `CMSEncoderCreate` function.
- `encodedContentOut`: On return, points to the encoded message. You must use the `CFRelease` function to free this reference when you are finished using it.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).

## Discussion

This is the last function in the sequence of encoding functions you call when creating a signed or encrypted message. In many cases, you can call the `CMSEncode` function alone instead of using the sequence of encoding functions.
