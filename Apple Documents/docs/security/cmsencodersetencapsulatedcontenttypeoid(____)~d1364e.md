---
title: "CMSEncoderSetEncapsulatedContentTypeOID(_:_:)"
path: /documentation/security/cmsencodersetencapsulatedcontenttypeoid(_:_:)
url: https://developer.apple.com/documentation/security/cmsencodersetencapsulatedcontenttypeoid(_:_:)
kind: func
module: Security
platforms: "macOS 10.7+"
---

# CMSEncoderSetEncapsulatedContentTypeOID(_:_:)

*Function*

Specifies an object identifier for the encapsulated data of a signed message.

**Availability:** macOS 10.7+

```swift
func CMSEncoderSetEncapsulatedContentTypeOID(_ cmsEncoder: CMSEncoder, _ eContentTypeOID: CFTypeRef) -> OSStatus
```

## Parameters

- `cmsEncoder`: The CMSEncoder reference returned by the `CMSEncoderCreate` function.
- `eContentTypeOID`: The object identifier for the encapsulated data in a signed message.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).

## Discussion

In a signed message, the signed data consists of any type of content (referred to as the *encapsulated content*, because it is encapsulated in the signed data) plus the signature values. You can indicate the content type of the encapsulated data by specifying an object identifier (OID) in the `eContentTypeOID` parameter of this function, in the form of a Core Foundation string—`CFSTR("1.2.840.113549.1.7.1")`, for example.

The default value for the OID (used if this function is not called) is `id-data`. This is the normal encapsulated content type for applications such as S/MIME, which uses it to indicate MIME-encoded content. You can pass any value that is meaningful to your application. Examples of CMS OIDs are listed in [http://www.imc.org/ietf-smime/other-smime-oids.asn](http://www.imc.org/ietf-smime/other-smime-oids.asn).

If you do call this function, you must call it before the first call to the `CMSEncoderUpdateContent` function.

## See Also

### Related Documentation

- [`CMSDecoderCopyEncapsulatedContentType(_:_:)`](cmsdecodercopyencapsulatedcontenttype(____)~978e0a.md) — Obtains the object identifier for the encapsulated data of a signed message.
- [`CMSEncoderUpdateContent(_:_:_:)`](cmsencoderupdatecontent(______)~53c308.md) — Feeds content bytes into the encoder.
- [`CMSEncoderCreate(_:)`](cmsencodercreate(__)~605498.md) — Creates a CMSEncoder reference.
- [`CMSEncoderCopyEncapsulatedContentType(_:_:)`](cmsencodercopyencapsulatedcontenttype(____)~15ee8d.md) — Obtains the object identifier for the encapsulated data of a signed message.
