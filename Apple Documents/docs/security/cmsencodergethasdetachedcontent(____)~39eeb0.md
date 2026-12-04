---
title: "CMSEncoderGetHasDetachedContent(_:_:)"
path: /documentation/security/cmsencodergethasdetachedcontent(_:_:)
url: https://developer.apple.com/documentation/security/cmsencodergethasdetachedcontent(_:_:)
kind: func
module: Security
platforms: "macOS 10.5+"
---

# CMSEncoderGetHasDetachedContent(_:_:)

*Function*

Indicates whether the message is to have detached content.

**Availability:** macOS 10.5+

```swift
func CMSEncoderGetHasDetachedContent(_ cmsEncoder: CMSEncoder, _ detachedContentOut: UnsafeMutablePointer<DarwinBoolean>) -> OSStatus
```

## Parameters

- `cmsEncoder`: The CMSEncoder reference returned by the `CMSEncoderCreate` function.
- `detachedContentOut`: Returns `TRUE` if the message has detached content.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).

## Discussion

This function returns the value specified in `CMSEncoderSetHasDetachedContent` if that function has been called; otherwise it returns `FALSE`.

## See Also

### Related Documentation

- [`CMSEncoderSetHasDetachedContent(_:_:)`](cmsencodersethasdetachedcontent(____)~c1f4b6.md) — Specifies whether the signed data is to be separate from the message.
- [`CMSDecoderCreate(_:)`](cmsdecodercreate(__)~9737a0.md) — Creates a CMSDecoder reference.
