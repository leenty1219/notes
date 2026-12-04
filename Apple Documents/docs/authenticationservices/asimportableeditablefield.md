---
title: "ASImportableEditableField"
path: /documentation/authenticationservices/asimportableeditablefield
url: https://developer.apple.com/documentation/authenticationservices/asimportableeditablefield
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableEditableField

*Structure*

A field that someone can edit within a credential.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct ASImportableEditableField
```

## Overview

Examples of editable fields include [`userName`](asimportablecredential/basicauthentication/username.md) and [`password`](asimportablecredential/basicauthentication/password.md) in [`ASImportableCredential.BasicAuthentication`](asimportablecredential/basicauthentication.md).

This type is a representation of `EditableField` as defined in the Credential Exchange Format (CXF) specification. You can supply a JSON representation of a CXF `EditableField` to initialize an instance of this struct by using a [`JSONDecoder`](../foundation/jsondecoder.md) and calling [`decode(_:from:)`](../foundation/jsondecoder/decode(__from_)~4b90f4.md).

## Topics

### Creating an editable field

- [`init(id:fieldType:value:label:)`](asimportableeditablefield/init(id_fieldtype_value_label_)~8d2617.md) — Creates an editable field instance.

### Accessing field properties

- [`id`](asimportableeditablefield/id.md) — A unique identifier for this editable field.
- [`fieldType`](asimportableeditablefield/fieldtype-swift.property.md) — The type of this editable field.
- [`ASImportableEditableField.FieldType`](asimportableeditablefield/fieldtype-swift.enum.md) — An enumeration of editable field types.
- [`value`](asimportableeditablefield/value.md) — The value stored in this editable field.
- [`label`](asimportableeditablefield/label.md) — A value describing the field, if any.

## Relationships

### Conforms To

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing authentication properties

- [`password`](asimportablecredential/basicauthentication/password.md) — The password associated with the credential.
