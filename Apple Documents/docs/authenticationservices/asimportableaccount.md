---
title: "ASImportableAccount"
path: /documentation/authenticationservices/asimportableaccount
url: https://developer.apple.com/documentation/authenticationservices/asimportableaccount
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableAccount

*Structure*

An account for use in importing and exporting credentials.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct ASImportableAccount
```

## Overview

This type is a representation of `Account` as defined in the Credential Exchange Format (CXF) specification. You can supply a JSON representation of a CXF `Account` to initialize an instance of this struct by using a [`JSONDecoder`](../foundation/jsondecoder.md) and calling [`decode(_:from:)`](../foundation/jsondecoder/decode(__from_)~4b90f4.md). When using a [`JSONDecoder`](../foundation/jsondecoder.md), set the [`dateDecodingStrategy`](../foundation/jsondecoder/datedecodingstrategy-swift.property.md) property of the decoder to [`JSONDecoder.DateDecodingStrategy.secondsSince1970`](../foundation/jsondecoder/datedecodingstrategy-swift.enum/secondssince1970.md).

The account represents the user of the password manager app itself. You can export multiple accounts together by including them in an [`ASExportedCredentialData`](asexportedcredentialdata.md) instance.

## Topics

### Creating an account

- [`init(id:userName:email:fullName:collections:items:)`](asimportableaccount/init(id_username_email_fullname_collections_items_)~0c1fdc.md) — Creates an account instance from its required and optional properties.

### Accessing account properties

- [`id`](asimportableaccount/id.md) — A unique identifier for the account.
- [`userName`](asimportableaccount/username.md) — The username associated with the account.
- [`email`](asimportableaccount/email.md) — The email address associated with this account.
- [`fullName`](asimportableaccount/fullname.md) — The full name of the account owner, if provided.
- [`collections`](asimportableaccount/collections.md) — The collections stored in this account.
- [`ASImportableCollection`](asimportablecollection.md) — A collection of items and subcollections for use in import and export.
- [`items`](asimportableaccount/items.md) — All items stored in the account.
- [`ASImportableItem`](asimportableitem.md) — An item for use in import and export.

## Relationships

### Conforms To

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing accounts

- [`accounts`](asexportedcredentialdata/accounts.md) — An array of importable accounts.
