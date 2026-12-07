---
title: "CMSEncoderAddSignedAttributes(_:_:)"
path: /documentation/security/cmsencoderaddsignedattributes(_:_:)
url: https://developer.apple.com/documentation/security/cmsencoderaddsignedattributes(_:_:)
kind: func
module: Security
platforms: "macOS 10.5+"
---

# CMSEncoderAddSignedAttributes(_:_:)

*Function*

Specifies attributes for a signed message.

**Availability:** macOS 10.5+

```swift
func CMSEncoderAddSignedAttributes(_ cmsEncoder: CMSEncoder, _ signedAttributes: CMSSignedAttributes) -> OSStatus
```

## Parameters

- `cmsEncoder`: The CMSEncoder reference returned by the `CMSEncoderCreate` function.
- `signedAttributes`: Attribute flags as defined in [`CMSSignedAttributes`](cmssignedattributes.md).

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).

## Discussion

Attributes are optional for signed messages. They are not used for other types of CMS messages.  The use of attributes is described in section 2.5 of the S/MIME 3.1 specification.

If you do call this function, you must call it before the first call to the [`CMSEncoderUpdateContent(_:_:_:)`](cmsencoderupdatecontent(______)~53c308.md) function.

## See Also

### Related Documentation

- [`CMSEncoderUpdateContent(_:_:_:)`](cmsencoderupdatecontent(______)~53c308.md) — Feeds content bytes into the encoder.
- [`CMSEncoderCreate(_:)`](cmsencodercreate(__)~605498.md) — Creates a CMSEncoder reference.
