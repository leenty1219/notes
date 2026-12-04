---
title: "deriveKey(inputKeyMaterial:salt:info:outputByteCount:)"
path: /documentation/cryptokit/hkdf/derivekey(inputkeymaterial:salt:info:outputbytecount:)
url: https://developer.apple.com/documentation/cryptokit/hkdf/derivekey(inputkeymaterial:salt:info:outputbytecount:)
kind: method
module: Apple CryptoKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# deriveKey(inputKeyMaterial:salt:info:outputByteCount:)

*Type Method*

Derives a symmetric encryption key from a main key or passcode using HKDF key derivation with information and salt you specify.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
static func deriveKey<Salt, Info>(inputKeyMaterial: SymmetricKey, salt: Salt, info: Info, outputByteCount: Int) -> SymmetricKey where Salt : DataProtocol, Info : DataProtocol
```

## Parameters

- `inputKeyMaterial`: The main key or passcode the derivation function uses to derive a key.
- `salt`: The salt to use for key derivation.
- `info`: The shared information to use for key derivation.
- `outputByteCount`: The length in bytes of the resulting symmetric key.

## Return Value

The derived symmetric key.

## See Also

### Deriving a key

- [`deriveKey(inputKeyMaterial:outputByteCount:)`](derivekey(inputkeymaterial_outputbytecount_)~a88a18.md) — Derives a symmetric encryption key from a main key or passcode using HKDF key derivation.
- [`deriveKey(inputKeyMaterial:info:outputByteCount:)`](derivekey(inputkeymaterial_info_outputbytecount_)~cf3562.md) — Derives a symmetric encryption key from a main key or passcode using HKDF key derivation with information you specify.
- [`deriveKey(inputKeyMaterial:salt:outputByteCount:)`](derivekey(inputkeymaterial_salt_outputbytecount_)~9bf816.md) — Derives a symmetric encryption key from a main key or passcode using HKDF key derivation with salt that you specify.
