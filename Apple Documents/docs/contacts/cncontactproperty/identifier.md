---
title: "identifier"
path: /documentation/contacts/cncontactproperty/identifier
url: https://developer.apple.com/documentation/contacts/cncontactproperty/identifier
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# identifier

*Instance Property*

The identifier of the labeled value in the array of labeled.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var identifier: String? { get }
```

## Discussion

Identifier is used only for properties in labeled arrays. If the property is not an array of labeled values, the value of the identifier is `nil`.

## See Also

### Getting the Property Information

- [`key`](key.md) — The key of the contact property.
- [`value`](value.md) — The value of the property.
- [`label`](label.md) — The label of the labeled value of the property array.
