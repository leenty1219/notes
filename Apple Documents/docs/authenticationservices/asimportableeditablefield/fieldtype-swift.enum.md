---
title: "ASImportableEditableField.FieldType"
path: /documentation/authenticationservices/asimportableeditablefield/fieldtype-swift.enum
url: https://developer.apple.com/documentation/authenticationservices/asimportableeditablefield/fieldtype-swift.enum
kind: enum
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableEditableField.FieldType

*Enumeration*

An enumeration of editable field types.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
enum FieldType
```

## Topics

### Determining field type

- [`ASImportableEditableField.FieldType.boolean`](fieldtype-swift.enum/boolean.md) — A type for a Boolean value field.
- [`ASImportableEditableField.FieldType.concealedString`](fieldtype-swift.enum/concealedstring.md) — A type for a concealed string field.
- [`ASImportableEditableField.FieldType.date`](fieldtype-swift.enum/date.md) — A type for a date field.
- [`ASImportableEditableField.FieldType.email`](fieldtype-swift.enum/email.md) — A type for an email field.
- [`ASImportableEditableField.FieldType.number`](fieldtype-swift.enum/number.md) — A type for a number field.
- [`ASImportableEditableField.FieldType.string`](fieldtype-swift.enum/string.md) — A type for a concealed string field.

### Enumeration Cases

- [`ASImportableEditableField.FieldType.countryCode`](fieldtype-swift.enum/countrycode.md)
- [`ASImportableEditableField.FieldType.subdivisionCode`](fieldtype-swift.enum/subdivisioncode.md)
- [`ASImportableEditableField.FieldType.wifiNetworkSecurityType`](fieldtype-swift.enum/wifinetworksecuritytype.md)
- [`ASImportableEditableField.FieldType.yearMonth`](fieldtype-swift.enum/yearmonth.md)

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing field properties

- [`id`](id.md) — A unique identifier for this editable field.
- [`fieldType`](fieldtype-swift.property.md) — The type of this editable field.
- [`value`](value.md) — The value stored in this editable field.
- [`label`](label.md) — A value describing the field, if any.
