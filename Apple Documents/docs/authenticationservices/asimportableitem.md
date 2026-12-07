---
title: "ASImportableItem"
path: /documentation/authenticationservices/asimportableitem
url: https://developer.apple.com/documentation/authenticationservices/asimportableitem
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableItem

*Structure*

An item for use in import and export.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct ASImportableItem
```

## Overview

An item represents an account for a service stored by the password manager. One item can store multiple credentials. For example, to represent an account with a password and a passkey, use an item with two credentials: a [`ASImportableCredential.BasicAuthentication`](asimportablecredential/basicauthentication.md) password and a [`ASImportableCredential.Passkey`](asimportablecredential/passkey.md).

This type is a representation of `Item` as defined in the Credential Exchange Format (CXF) specification. You can supply a JSON representation of a CXF `Item` to initialize an instance of this struct by using a [`JSONDecoder`](../foundation/jsondecoder.md) and calling [`decode(_:from:)`](../foundation/jsondecoder/decode(__from_)~4b90f4.md).

## Topics

### Accessing item properties

- [`id`](asimportableitem/id.md) — A unique identifier for the item.
- [`created`](asimportableitem/created.md) — The item’s creation date and time.
- [`lastModified`](asimportableitem/lastmodified.md) — The item’s last modified date and time.
- [`subtitle`](asimportableitem/subtitle.md) — A subtitle or description of this item, if any.
- [`credentials`](asimportableitem/credentials.md) — The credentials associated with this item.
- [`ASImportableCredential`](asimportablecredential.md) — A credential for use in import and export.
- [`tags`](asimportableitem/tags.md) — The user-defined tags associated with this item, if any.

### Initializers

- [`init(id:created:lastModified:title:subtitle:favorite:scope:credentials:tags:)`](asimportableitem/init(id_created_lastmodified_title_subtitle_favorite_scope_credentials_tags_)~f9b725.md)
- [`init(id:created:lastModified:title:subtitle:favorite:scope:credentials:tags:extensions:)`](asimportableitem/init(id_created_lastmodified_title_subtitle_favorite_scope_credentials_tags_extensions_)~29cce7.md)
- [`init(id:title:subtitle:favorite:scope:credentials:tags:)`](asimportableitem/init(id_title_subtitle_favorite_scope_credentials_tags_)~344ca2.md)

### Instance Properties

- [`extensions`](asimportableitem/extensions.md) — The extensions associated with this item.
- [`favorite`](asimportableitem/favorite.md) — Indicate whether this is a “favorite” item.
- [`scope`](asimportableitem/scope.md) — The scope for where the credential can be used.
- [`title`](asimportableitem/title.md) — The user-defined name or title of this item.

## Relationships

### Conforms To

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing account properties

- [`id`](asimportableaccount/id.md) — A unique identifier for the account.
- [`userName`](asimportableaccount/username.md) — The username associated with the account.
- [`email`](asimportableaccount/email.md) — The email address associated with this account.
- [`fullName`](asimportableaccount/fullname.md) — The full name of the account owner, if provided.
- [`collections`](asimportableaccount/collections.md) — The collections stored in this account.
- [`ASImportableCollection`](asimportablecollection.md) — A collection of items and subcollections for use in import and export.
- [`items`](asimportableaccount/items.md) — All items stored in the account.
