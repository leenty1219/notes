---
title: "string(from:)"
path: /documentation/contacts/cncontactformatter/string(from:)
url: https://developer.apple.com/documentation/contacts/cncontactformatter/string(from:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# string(from:)

*Instance Method*

Formats the contact name.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
func string(from contact: CNContact) -> String?
```

## Parameters

- `contact`: The contact whose name is to be formatted.

## Return Value

The formatted contact name.

## See Also

### Creating a formatted string

- [`string(from:style:)`](string(from_style_)~80bc24.md) — Returns the contact name, formatted with the specified formatter.
