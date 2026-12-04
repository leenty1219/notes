---
title: "string(from:style:)"
path: /documentation/contacts/cncontactformatter/string(from:style:)
url: https://developer.apple.com/documentation/contacts/cncontactformatter/string(from:style:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# string(from:style:)

*Type Method*

Returns the contact name, formatted with the specified formatter.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class func string(from contact: CNContact, style: CNContactFormatterStyle) -> String?
```

## Parameters

- `contact`: The contact whose name is to be formatted.
- `style`: The formatting style to be used for the contact name.

## Return Value

The formatted contact name.

## See Also

### Creating a formatted string

- [`string(from:)`](string(from_)~d8553b.md) — Formats the contact name.
