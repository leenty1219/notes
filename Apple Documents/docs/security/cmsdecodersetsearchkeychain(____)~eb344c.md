---
title: "CMSDecoderSetSearchKeychain(_:_:)"
path: /documentation/security/cmsdecodersetsearchkeychain(_:_:)
url: https://developer.apple.com/documentation/security/cmsdecodersetsearchkeychain(_:_:)
kind: func
module: Security
platforms: "macOS 10.5+ (deprecated 10.13)"
---

# CMSDecoderSetSearchKeychain(_:_:)

*Function*

Specifies the keychains to search for intermediate certificates to be used in verifying a signed message’s signer certificates.

**Availability:** macOS 10.5+ (deprecated 10.13)

```swift
func CMSDecoderSetSearchKeychain(_ cmsDecoder: CMSDecoder, _ keychainOrArray: CFTypeRef) -> OSStatus
```

## Parameters

- `cmsDecoder`: The CMSDecoder reference returned by the `CMSDecoderCreate` function.
- `keychainOrArray`: Either a single keychain to search, specified as a keychain object (type `SecKeychainRef`), or a set of keychains specified as a `CFArray` of keychain objects. If you specify an empty `CFArrayRef`, no keychains are searched for intermediate certificates.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).

## Discussion

If you don’t call this function, the decoder uses the default keychain search list to search for intermediate certificates.

If you do call this function, you must call it before you call the `CMSDecoderCopySignerStatus` function.

## See Also

### Related Documentation

- [`CMSDecoderCreate(_:)`](cmsdecodercreate(__)~9737a0.md) — Creates a CMSDecoder reference.
