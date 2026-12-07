---
title: "deriveKey(inputKeyMaterial:salt:outputByteCount:)"
path: /documentation/cryptokit/hkdf/derivekey(inputkeymaterial:salt:outputbytecount:)
url: https://developer.apple.com/documentation/cryptokit/hkdf/derivekey(inputkeymaterial:salt:outputbytecount:)
kind: method
module: Apple CryptoKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# deriveKey(inputKeyMaterial:salt:outputByteCount:)

*Type Method*

Derives a symmetric encryption key from a main key or passcode using HKDF key derivation with salt that you specify.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
static func deriveKey<Salt>(inputKeyMaterial: SymmetricKey, salt: Salt, outputByteCount: Int) -> SymmetricKey where Salt : DataProtocol
```

## Parameters

- `inputKeyMaterial`: The main key or passcode the derivation function uses to derive a key.
- `salt`: The salt to use for key derivation.
- `outputByteCount`: The length in bytes of the resulting symmetric key.

## Return Value

The derived symmetric key.

## See Also

### Deriving a key

- [`deriveKey(inputKeyMaterial:outputByteCount:)`](derivekey(inputkeymaterial_outputbytecount_)~a88a18.md) — Derives a symmetric encryption key from a main key or passcode using HKDF key derivation.
- [`deriveKey(inputKeyMaterial:info:outputByteCount:)`](derivekey(inputkeymaterial_info_outputbytecount_)~cf3562.md) — Derives a symmetric encryption key from a main key or passcode using HKDF key derivation with information you specify.
- [`deriveKey(inputKeyMaterial:salt:info:outputByteCount:)`](derivekey(inputkeymaterial_salt_info_outputbytecount_)~985234.md) — Derives a symmetric encryption key from a main key or passcode using HKDF key derivation with information and salt you specify.
