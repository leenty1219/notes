---
title: "Cryptographic Message Syntax Services"
path: /documentation/security/cryptographic-message-syntax-services
url: https://developer.apple.com/documentation/security/cryptographic-message-syntax-services
kind: collectionGroup
module: Security
---

# Cryptographic Message Syntax Services

*API Collection*

Cryptographically sign and encrypt S/MIME messages.

## Overview

When you want to exchange data securely using the Multipurpose Internet Mail Extensions (MIME) protocol, you use the version of the protocol known as S/MIME defined in [RFC 3851](https://tools.ietf.org/html/rfc3851). This allows you to, among other things, ensure data integrity through digital signatures and data confidentiality through encryption. S/MIME in turn relies on the Cryptographic Message Syntax (CMS) protocol defined in [RFC 3852](https://tools.ietf.org/html/rfc3852) to carry out these operations.

Cryptographic message syntax services provides encoder objects that perform encryption using the CMS protocol’s enveloped-data content type and sign using the signed-data content type. When a message is both signed and encrypted, the enveloped data content contains the signed data content. That is, the message is first signed and then the signed content is encrypted.

## Topics

### The Encoder

- [`CMSEncoderCreate(_:)`](cmsencodercreate(__)~605498.md) — Creates a CMSEncoder reference.
- [`CMSEncoder`](cmsencoder.md) — Opaque reference to a CMS encoder object.
- [`CMSEncoderGetTypeID()`](cmsencodergettypeid().md) — Returns the type identifier for the CMSEncoder opaque type.

### Message Creation

- [`CMSEncoderAddSigners(_:_:)`](cmsencoderaddsigners(____)~9176ad.md) — Specifies signers of the message.
- [`CMSEncoderAddRecipients(_:_:)`](cmsencoderaddrecipients(____)~8bbbc4.md) — Specifies a message is to be encrypted and specifies the recipients of the message.
- [`CMSEncoderSetHasDetachedContent(_:_:)`](cmsencodersethasdetachedcontent(____)~c1f4b6.md) — Specifies whether the signed data is to be separate from the message.
- [`CMSEncoderSetEncapsulatedContentTypeOID(_:_:)`](cmsencodersetencapsulatedcontenttypeoid(____)~d1364e.md) — Specifies an object identifier for the encapsulated data of a signed message.
- [`CMSEncoderAddSupportingCerts(_:_:)`](cmsencoderaddsupportingcerts(____)~25da45.md) — Adds certificates to a message.
- [`CMSEncoderAddSignedAttributes(_:_:)`](cmsencoderaddsignedattributes(____)~7dde89.md) — Specifies attributes for a signed message.
- [`CMSSignedAttributes`](cmssignedattributes.md) — Optional attributes you can add to a signed message.
- [`CMSEncoderSetCertificateChainMode(_:_:)`](cmsencodersetcertificatechainmode(____)~4de0f4.md) — Specifies which certificates to include in a signed CMS message.
- [`CMSCertificateChainMode`](cmscertificatechainmode.md) — Constants that can be set to specify what certificates to include in a signed message.
- [`CMSEncoderSetSignerAlgorithm(_:_:)`](cmsencodersetsigneralgorithm(____)~c34156.md) — Sets the digest algorithm to use for the signer.

### Message Characteristics

- [`CMSEncoderCopySigners(_:_:)`](cmsencodercopysigners(____)~0b860a.md) — Obtains the array of signers specified with the `CMSEncoderAddSigners` function.
- [`CMSEncoderCopyRecipients(_:_:)`](cmsencodercopyrecipients(____)~6984dc.md) — Obtains the array of recipients specified with the `CMSEncoderAddRecipients` function.
- [`CMSEncoderGetHasDetachedContent(_:_:)`](cmsencodergethasdetachedcontent(____)~39eeb0.md) — Indicates whether the message is to have detached content.
- [`CMSEncoderCopyEncapsulatedContentType(_:_:)`](cmsencodercopyencapsulatedcontenttype(____)~15ee8d.md) — Obtains the object identifier for the encapsulated data of a signed message.
- [`CMSEncoderCopySupportingCerts(_:_:)`](cmsencodercopysupportingcerts(____)~3bded6.md) — Obtains the certificates added to a message with `CMSEncoderAddSupportingCerts`.
- [`CMSEncoderGetCertificateChainMode(_:_:)`](cmsencodergetcertificatechainmode(____)~e43bdb.md) — Obtains a constant that indicates which certificates are to be included in a signed CMS message.

### Encoding

- [`CMSEncoderUpdateContent(_:_:_:)`](cmsencoderupdatecontent(______)~53c308.md) — Feeds content bytes into the encoder.
- [`CMSEncoderCopyEncodedContent(_:_:)`](cmsencodercopyencodedcontent(____)~cd0db3.md) — Finishes encoding the message and obtains the encoded result.
- [`CMSEncodeContent(_:_:_:_:_:_:_:_:)`](cmsencodecontent(________________)~a0f4e9.md) — Encodes a message and obtains the result in one high-level function call.

### The Decoder

- [`CMSDecoderCreate(_:)`](cmsdecodercreate(__)~9737a0.md) — Creates a CMSDecoder reference.
- [`CMSDecoder`](cmsdecoder.md) — An opaque reference to a CMS decoder object.
- [`CMSDecoderGetTypeID()`](cmsdecodergettypeid().md) — Returns the type identifier for the CMSDecoder opaque type.

### Decoding

- [`CMSDecoderUpdateMessage(_:_:_:)`](cmsdecoderupdatemessage(______)~ad6870.md) — Feeds raw bytes of the message to be decoded into the decoder.
- [`CMSDecoderFinalizeMessage(_:)`](cmsdecoderfinalizemessage(__)~a55ccd.md) — Indicates that there is no more data to decode.
- [`CMSDecoderSetDetachedContent(_:_:)`](cmsdecodersetdetachedcontent(____)~8303aa.md) — Specifies the message’s detached content, if any.
- [`CMSDecoderCopyDetachedContent(_:_:)`](cmsdecodercopydetachedcontent(____)~023fb8.md) — Obtains the detached content specified with the `CMSDecoderSetDetachedContent` function.

### Signature Verification

- [`CMSDecoderSetSearchKeychain(_:_:)`](cmsdecodersetsearchkeychain(____)~eb344c.md) — Specifies the keychains to search for intermediate certificates to be used in verifying a signed message’s signer certificates. *(deprecated)*
- [`CMSDecoderGetNumSigners(_:_:)`](cmsdecodergetnumsigners(____)~27f802.md) — Obtains the number of signers of a message.
- [`CMSDecoderCopySignerEmailAddress(_:_:_:)`](cmsdecodercopysigneremailaddress(______)~babf1d.md) — Obtains the email address of the specified signer of a CMS message.
- [`CMSDecoderCopySignerCert(_:_:_:)`](cmsdecodercopysignercert(______)~5af843.md) — Obtains the certificate of the specified signer of a CMS message.
- [`CMSDecoderCopySignerStatus(_:_:_:_:_:_:_:)`](cmsdecodercopysignerstatus(______________)~db950e.md) — Obtains the status of a CMS message’s signature.
- [`CMSSignerStatus`](cmssignerstatus.md) — The constants that indicate the status of the signature and signer information in a signed message.

### Message Content

- [`CMSDecoderIsContentEncrypted(_:_:)`](cmsdecoderiscontentencrypted(____)~ce1d5b.md) — Determines whether a CMS message was encrypted.
- [`CMSDecoderCopyEncapsulatedContentType(_:_:)`](cmsdecodercopyencapsulatedcontenttype(____)~978e0a.md) — Obtains the object identifier for the encapsulated data of a signed message.
- [`CMSDecoderCopyAllCerts(_:_:)`](cmsdecodercopyallcerts(____)~857179.md) — Obtains an array of all of the certificates in a message.
- [`CMSDecoderCopyContent(_:_:)`](cmsdecodercopycontent(____)~5c7342.md) — Obtains the message content, if any.

### Timestamps

- [`CMSDecoderCopySignerSigningTime(_:_:_:)`](cmsdecodercopysignersigningtime(______)~23bfdb.md) — Obtains the signing time of a CMS message, if present.
- [`CMSDecoderCopySignerTimestamp(_:_:_:)`](cmsdecodercopysignertimestamp(______)~3e5a03.md) — Returns the timestamp of a signer of a CMS message, if present.
- [`CMSDecoderCopySignerTimestampCertificates(_:_:_:)`](cmsdecodercopysignertimestampcertificates(______)~3ec64e.md) — Returns an array containing the certificates from a timestamp response.
- [`CMSDecoderCopySignerTimestampWithPolicy(_:_:_:_:)`](cmsdecodercopysignertimestampwithpolicy(________)~750bfc.md) — Returns the timestamp of a signer of a CMS message using a given policy, if present.
- [`CMSEncoderCopySignerTimestamp(_:_:_:)`](cmsencodercopysignertimestamp(______)~1d2552.md) — Returns the timestamp of a signer of a CMS message, if present.
- [`CMSEncoderCopySignerTimestampWithPolicy(_:_:_:_:)`](cmsencodercopysignertimestampwithpolicy(________)~0a8f27.md) — Returns the timestamp of a signer of a CMS message using a particular policy, if present.
