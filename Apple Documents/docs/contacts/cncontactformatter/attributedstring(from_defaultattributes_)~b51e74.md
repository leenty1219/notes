---
title: "attributedString(from:defaultAttributes:)"
path: /documentation/contacts/cncontactformatter/attributedstring(from:defaultattributes:)
url: https://developer.apple.com/documentation/contacts/cncontactformatter/attributedstring(from:defaultattributes:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# attributedString(from:defaultAttributes:)

*Instance Method*

Formats the contact name as an attributed string.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
func attributedString(from contact: CNContact, defaultAttributes attributes: [AnyHashable : Any]? = nil) -> NSAttributedString?
```

## Parameters

- `contact`: The contact whose name is to be formatted.
- `attributes`: The default attributes to use. For more information, see [`Formatter`](../../foundation/formatter.md).

## Return Value

The formatted contact name as an attributed string.

## Discussion

This method behaves similarly to [`string(from:style:)`](string(from_style_)~80bc24.md), except that it returns an attributed string. It includes the attribute key [`CNContactPropertyAttribute`](../cncontactpropertyattribute.md) whose attribute values are contact property keys, such as [`CNContactGivenNameKey`](../cncontactgivennamekey.md). This identifies the name components in the formatted contact name.

## See Also

### Creating a formatted attributed string

- [`attributedString(from:style:defaultAttributes:)`](attributedstring(from_style_defaultattributes_)~7ff22a.md) — Formats the contact name as an attributed string.
