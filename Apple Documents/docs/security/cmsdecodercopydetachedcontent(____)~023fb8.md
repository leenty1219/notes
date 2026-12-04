---
title: "CMSDecoderCopyDetachedContent(_:_:)"
path: /documentation/security/cmsdecodercopydetachedcontent(_:_:)
url: https://developer.apple.com/documentation/security/cmsdecodercopydetachedcontent(_:_:)
kind: func
module: Security
platforms: "macOS 10.5+"
---

# CMSDecoderCopyDetachedContent(_:_:)

*Function*

Obtains the detached content specified with the `CMSDecoderSetDetachedContent` function.

**Availability:** macOS 10.5+

```swift
func CMSDecoderCopyDetachedContent(_ cmsDecoder: CMSDecoder, _ detachedContentOut: UnsafeMutablePointer<CFData?>) -> OSStatus
```

## Parameters

- `cmsDecoder`: The CMSDecoder reference returned by the `CMSDecoderCreate` function.
- `detachedContentOut`: On return, points to the data reference specified by an earlier call to the `CMSDecoderSetDetachedContent` function. Returns a NULL data reference if no detached content has been specified. You must use the `CFRelease` function to free this reference when you are finished using it.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).

## See Also

### Related Documentation

- [`CMSDecoderCreate(_:)`](cmsdecodercreate(__)~9737a0.md) — Creates a CMSDecoder reference.
