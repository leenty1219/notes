---
title: "Keys"
path: /documentation/security/keys
url: https://developer.apple.com/documentation/security/keys
kind: collectionGroup
module: Security
---

# Keys

*API Collection*

Generate, store, and use cryptographic keys.

## Overview

Cryptographic keys are strings of bytes that you combine with other data in specialized mathematical operations to enhance security. At the lowest level, this usually means participating in either encryption and decryption or digital signing and verification. You can use these basic operations directly, such as when you encrypt data before sending it through an insecure channel. You also use them implicitly, such as when you verify the digital signature on a certificate as a byproduct of a trust evaluation.

Keys vary based on the operations they support. For example, you use public and private key pairs to perform asymmetric encryption, whereas you use symmetric keys to conduct symmetric encryption. Similarly, one key might work for a 1024-bit RSA algorithm, while another might be suitable for a 256-bit elliptic curve algorithm. Use the functions in this section when you need to handle cryptographic keys.

## Topics

### Essentials

- [Getting an Existing Key](getting-an-existing-key.md) — Learn how to obtain an existing cryptographic key.
- [Storing Keys in the Keychain](storing-keys-in-the-keychain.md) — Store and access cryptographic keys in the keychain.
- [`SecKey`](seckey.md) — An object that represents a cryptographic key.
- [`SecKeyGetTypeID()`](seckeygettypeid().md) — Returns the unique identifier of the opaque type to which a key object belongs.

### Key Generation

- [Generating New Cryptographic Keys](generating-new-cryptographic-keys.md) — Create both asymmetric and symmetric cryptographic keys.
- [Protecting keys with the Secure Enclave](protecting-keys-with-the-secure-enclave.md) — Create an extra layer of security for your private keys.
- [`SecKeyCreateRandomKey(_:_:)`](seckeycreaterandomkey(____)~847d69.md) — Generates a new public-private key pair.
- [`SecKeyCopyPublicKey(_:)`](seckeycopypublickey(__)~20796b.md) — Gets the public key associated with the given private key.
- [Key Generation Attributes](key-generation-attributes.md) — Use attribute dictionary keys during cryptographic key generation.

### Examining Keys

- [`SecKeyIsAlgorithmSupported(_:_:_:)`](seckeyisalgorithmsupported(______)~0f2916.md) — Returns a Boolean indicating whether a key is suitable for an operation using a certain algorithm.
- [`SecKeyGetBlockSize(_:)`](seckeygetblocksize(__)~69493d.md) — Gets the block length associated with a cryptographic key.
- [`SecKeyCopyAttributes(_:)`](seckeycopyattributes(__)~192bb1.md) — Gets the attributes of a given key.
- [`SecKeyAlgorithm`](seckeyalgorithm.md) — The algorithms that cryptographic keys enable.
- [`SecKeyOperationType`](seckeyoperationtype.md) — The types of operations that you can use a cryptographic key to perform.

### Import and Export

- [Storing Keys as Data](storing-keys-as-data.md) — Create an external representation of a key for transmission.
- [`SecKeyCopyExternalRepresentation(_:_:)`](seckeycopyexternalrepresentation(____)~47513e.md) — Returns an external representation of the given key suitable for the key’s type.
- [`SecKeyCreateWithData(_:_:_:)`](seckeycreatewithdata(______)~1ba090.md) — Restores a key from an external representation of that key.

### Key Exchange

- [`SecKeyCopyKeyExchangeResult(_:_:_:_:_:)`](seckeycopykeyexchangeresult(__________)~f8d48a.md) — Performs the Diffie-Hellman style of key exchange with optional key-derivation steps.
- [`SecKeyKeyExchangeParameter`](seckeykeyexchangeparameter.md) — The dictionary keys used to specify Diffie-Hellman key exchange parameters.

### Encryption

- [Using Keys for Encryption](using-keys-for-encryption.md) — Perform asymmetric and symmetric encryption and decryption using cryptographic keys.
- [`SecKeyCreateEncryptedData(_:_:_:_:)`](seckeycreateencrypteddata(________)~b74734.md) — Encrypts a block of data using a public key and specified algorithm.
- [`SecKeyCreateDecryptedData(_:_:_:_:)`](seckeycreatedecrypteddata(________)~103854.md) — Decrypts a block of data using a private key and specified algorithm.

### Digital Signatures

- [Signing and Verifying](signing-and-verifying.md) — Create and evaluate digital signatures to establish the validity of code or data.
- [`SecKeyCreateSignature(_:_:_:_:)`](seckeycreatesignature(________)~2f8198.md) — Creates the cryptographic signature for a block of data using a private key and specified algorithm.
- [`SecKeyVerifySignature(_:_:_:_:_:)`](seckeyverifysignature(__________)~63713c.md) — Verifies the cryptographic signature of a block of data using a public key and specified algorithm.

### Legacy iOS Key Operations

- [`SecKeyGeneratePair(_:_:_:)`](seckeygeneratepair(______)~36e88d.md) — Creates an asymmetric key pair. *(deprecated)*
- [`SecKeyEncrypt(_:_:_:_:_:_:)`](seckeyencrypt(____________)~2a6cd6.md) — Encrypts a block of plaintext. *(deprecated)*
- [`SecKeyDecrypt(_:_:_:_:_:_:)`](seckeydecrypt(____________)~b88451.md) — Decrypts a block of ciphertext. *(deprecated)*
- [`SecKeyRawSign(_:_:_:_:_:_:)`](seckeyrawsign(____________)~ff38da.md) — Generates a digital signature for a block of data. *(deprecated)*
- [`SecKeyRawVerify(_:_:_:_:_:_:)`](seckeyrawverify(____________)~f2a3cd.md) — Verifies a digital signature. *(deprecated)*
- [`SecPadding`](secpadding.md) — The types of padding to use when you create or verify a digital signature. *(deprecated)*

### Legacy macOS Key Operations

- [`SecKeyGeneratePairAsync(_:_:_:)`](seckeygeneratepairasync(______)~61812f.md) — Generates a public/private key pair. *(deprecated)*
- [`SecKeyGenerateSymmetric(_:_:)`](seckeygeneratesymmetric(____)~7bc0e3.md) — Generates a random symmetric key. *(deprecated)*
- [`SecKeyCreateFromData(_:_:_:)`](seckeycreatefromdata(______)~5ef4d8.md) — Constructs a SecKeyRef object for a symmetric key. *(deprecated)*
- [`SecKeyDeriveFromPassword(_:_:_:)`](seckeyderivefrompassword(______)~ec20aa.md) — Returns a key object in which the key data is derived from a password. *(deprecated)*
- [`SecKeyWrapSymmetric(_:_:_:_:)`](seckeywrapsymmetric(________)~3f0108.md) — Wraps a symmetric key with another key. *(deprecated)*
- [`SecKeyUnwrapSymmetric(_:_:_:_:)`](seckeyunwrapsymmetric(________)~fc16d0.md) — Unwraps a wrapped symmetric key. *(deprecated)*
- [`SecKeySizes`](seckeysizes.md) — The supported sizes for keys of various common types. *(deprecated)*
- [`SecKeyUsage`](seckeyusage.md) — The flags that indicate key usage in the `KeyUsage` extension of a certificate.
- [`SecPublicKeyHash`](secpublickeyhash.md) — A container for a 20-byte public key hash.
- [`SecKeyGeneratePairBlock`](seckeygeneratepairblock.md) — A block called with the results of a call to [`SecKeyGeneratePairAsync(_:_:_:)`](seckeygeneratepairasync(______)~61812f.md).
- [`SecCredentialType`](seccredentialtype.md) — The credential type to be returned by [`SecKeyGetCredentials`](seckeygetcredentials.md). *(deprecated)*
