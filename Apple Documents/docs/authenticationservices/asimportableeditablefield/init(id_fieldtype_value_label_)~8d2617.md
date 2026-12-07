---
title: "init(id:fieldType:value:label:)"
path: /documentation/authenticationservices/asimportableeditablefield/init(id:fieldtype:value:label:)
url: https://developer.apple.com/documentation/authenticationservices/asimportableeditablefield/init(id:fieldtype:value:label:)
kind: init
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# init(id:fieldType:value:label:)

*Initializer*

Creates an editable field instance.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
init(id: Data?, fieldType: ASImportableEditableField.FieldType, value: String, label: String? = nil)
```

## Parameters

- `id`: A unique identifier for this editable field.
- `fieldType`: The type of this editable field.
- `value`: The value stored in this editable field.
- `label`: A value describing the field, if any.
