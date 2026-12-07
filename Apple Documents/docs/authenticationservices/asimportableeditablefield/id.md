---
title: "id"
path: /documentation/authenticationservices/asimportableeditablefield/id
url: https://developer.apple.com/documentation/authenticationservices/asimportableeditablefield/id
kind: property
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# id

*Instance Property*

A unique identifier for this editable field.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
var id: Data?
```

## Discussion

The editable field doesn’t display this value to someone using the app.

## See Also

### Accessing field properties

- [`fieldType`](fieldtype-swift.property.md) — The type of this editable field.
- [`ASImportableEditableField.FieldType`](fieldtype-swift.enum.md) — An enumeration of editable field types.
- [`value`](value.md) — The value stored in this editable field.
- [`label`](label.md) — A value describing the field, if any.
