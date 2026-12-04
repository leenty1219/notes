---
title: "ASImportableCredential"
path: /documentation/authenticationservices/asimportablecredential
url: https://developer.apple.com/documentation/authenticationservices/asimportablecredential
kind: enum
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableCredential

*Enumeration*

A credential for use in import and export.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
enum ASImportableCredential
```

## Overview

A credential represents a piece of secure information associated with an item. `ASImportableCredential` currently supports the following kinds of credentials:

- Password (`BasicAuthentication`)
- Passkey
- Time-based one-time password (TOTP)
- Note
- Credit card

This type is a representation of `Credential` as defined in the Credential Exchange Format (CXF) specification. You can supply a JSON representation of a CXF `Credential` to initialize an instance of this struct by using a [`JSONDecoder`](../foundation/jsondecoder.md) and calling [`decode(_:from:)`](../foundation/jsondecoder/decode(__from_)~4b90f4.md).

## Topics

### Login credential types

- [`ASImportableCredential.basicAuthentication(_:)`](asimportablecredential/basicauthentication(__)~2640f8.md) — A password credential.
- [`ASImportableCredential.BasicAuthentication`](asimportablecredential/basicauthentication.md) — A type to represent a basic authentication password.
- [`ASImportableCredential.passkey(_:)`](asimportablecredential/passkey(__)~b439e3.md) — A passkey credential.
- [`ASImportableCredential.Passkey`](asimportablecredential/passkey.md) — A type to represent a passkey credential.
- [`ASImportableCredential.totp(_:)`](asimportablecredential/totp(__)~3356ef.md) — A time-based one-time password (TOTP) credential.
- [`ASImportableCredential.TOTP`](asimportablecredential/totp.md) — A type to represent a time-based one-time password generator (TOTP).

### Document credential types

- [`ASImportableCredential.note(_:)`](asimportablecredential/note(__)~9b77ed.md) — A note credential.
- [`ASImportableCredential.Note`](asimportablecredential/note.md) — A piece of text used to store some information about an item.

### Identity credential types

- [`ASImportableCredential.creditCard(_:)`](asimportablecredential/creditcard(__)~3728b1.md) — A credit card credential.
- [`ASImportableCredential.CreditCard`](asimportablecredential/creditcard.md) — A type to represent credit card information.

### Structures

- [`ASImportableCredential.APIKey`](asimportablecredential/apikey.md) — A representation of APIKey as defined in the [Credential Exchange Format (CXF) specs](https://fidoalliance.org/specs/cx/cxf-v1.0-rd-20250313.html)
- [`ASImportableCredential.Address`](asimportablecredential/address.md) — A representation of Address as defined in the [Credential Exchange Format (CXF) specs](https://fidoalliance.org/specs/cx/cxf-v1.0-rd-20250313.html) This represents a physical address.
- [`ASImportableCredential.CustomFields`](asimportablecredential/customfields.md) — A representation of CustomFields as defined in the [Credential Exchange Format (CXF) specs](https://fidoalliance.org/specs/cx/cxf-v1.0-rd-20250313.html)
- [`ASImportableCredential.DriversLicense`](asimportablecredential/driverslicense.md) — A representation of DriversLicense as defined in the [Credential Exchange Format (CXF) specs](https://fidoalliance.org/specs/cx/cxf-v1.0-rd-20250313.html)
- [`ASImportableCredential.GeneratedPassword`](asimportablecredential/generatedpassword.md) — A representation of GeneratedPassword as defined in the [Credential Exchange Format (CXF) specs](https://fidoalliance.org/specs/cx/cxf-v1.0-rd-20250313.html) This represents a machine-generated password.
- [`ASImportableCredential.IdentityDocument`](asimportablecredential/identitydocument.md) — A representation of IdentityDocument as defined in the [Credential Exchange Format (CXF) specs](https://fidoalliance.org/specs/cx/cxf-v1.0-rd-20250313.html) This represents any kind of document that can be used for identification.
- [`ASImportableCredential.ItemReference`](asimportablecredential/itemreference.md) — A representation of ItemReference as defined in the [Credential Exchange Format (CXF) specs](https://fidoalliance.org/specs/cx/cxf-v1.0-rd-20250313.html) This is a pointer to another Item.
- [`ASImportableCredential.Passport`](asimportablecredential/passport.md) — A representation of Passport as defined in the [Credential Exchange Format (CXF) specs](https://fidoalliance.org/specs/cx/cxf-v1.0-rd-20250313.html) This represents a passport document.
- [`ASImportableCredential.PersonName`](asimportablecredential/personname.md) — A representation of PersonName as defined in the [Credential Exchange Format (CXF) specs](https://fidoalliance.org/specs/cx/cxf-v1.0-rd-20250313.html) This represents a person’s name.
- [`ASImportableCredential.SSHKey`](asimportablecredential/sshkey.md) — A representation of SSHKey as defined in the [Credential Exchange Format (CXF) specs](https://fidoalliance.org/specs/cx/cxf-v1.0-rd-20250313.html)
- [`ASImportableCredential.WiFi`](asimportablecredential/wifi.md) — A representation of Wi-Fi Passphrase as defined in the [Credential Exchange Format (CXF) specs](https://fidoalliance.org/specs/cx/cxf-v1.0-rd-20250313.html) This represents a credential for a WiFi network..

### Enumeration Cases

- [`ASImportableCredential.address(_:)`](asimportablecredential/address(__)~b3337e.md)
- [`ASImportableCredential.apiKey(_:)`](asimportablecredential/apikey(__)~e368dd.md)
- [`ASImportableCredential.customFields(_:)`](asimportablecredential/customfields(__)~96abb3.md)
- [`ASImportableCredential.driversLicense(_:)`](asimportablecredential/driverslicense(__)~8abf0d.md)
- [`ASImportableCredential.generatedPassword(_:)`](asimportablecredential/generatedpassword(__)~7922df.md)
- [`ASImportableCredential.identityDocument(_:)`](asimportablecredential/identitydocument(__)~b06ae2.md)
- [`ASImportableCredential.itemReference(_:)`](asimportablecredential/itemreference(__)~510f1b.md)
- [`ASImportableCredential.passport(_:)`](asimportablecredential/passport(__)~a238bc.md)
- [`ASImportableCredential.personName(_:)`](asimportablecredential/personname(__)~ff619e.md)
- [`ASImportableCredential.sshKey(_:)`](asimportablecredential/sshkey(__)~0c0df0.md)
- [`ASImportableCredential.wifi(_:)`](asimportablecredential/wifi(__)~755bad.md)

## Relationships

### Conforms To

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing item properties

- [`id`](asimportableitem/id.md) — A unique identifier for the item.
- [`created`](asimportableitem/created.md) — The item’s creation date and time.
- [`lastModified`](asimportableitem/lastmodified.md) — The item’s last modified date and time.
- [`subtitle`](asimportableitem/subtitle.md) — A subtitle or description of this item, if any.
- [`credentials`](asimportableitem/credentials.md) — The credentials associated with this item.
- [`tags`](asimportableitem/tags.md) — The user-defined tags associated with this item, if any.
