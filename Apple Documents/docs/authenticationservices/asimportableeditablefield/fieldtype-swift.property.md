---
title: "fieldType"
path: /documentation/authenticationservices/asimportableeditablefield/fieldtype-swift.property
url: https://developer.apple.com/documentation/authenticationservices/asimportableeditablefield/fieldtype-swift.property
kind: property
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# fieldType

*Instance Property*

The type of this editable field.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
var fieldType: ASImportableEditableField.FieldType
```

## Discussion

This value must be one of:

- `string`
- `concealed-string`
- `email`
- `number`
- `boolean`
- `date`

## See Also

### Accessing field properties

- [`id`](id.md) — A unique identifier for this editable field.
- [`ASImportableEditableField.FieldType`](fieldtype-swift.enum.md) — An enumeration of editable field types.
- [`value`](value.md) — The value stored in this editable field.
- [`label`](label.md) — A value describing the field, if any.
