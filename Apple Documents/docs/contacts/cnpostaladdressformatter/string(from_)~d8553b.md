---
title: "string(from:)"
path: /documentation/contacts/cnpostaladdressformatter/string(from:)
url: https://developer.apple.com/documentation/contacts/cnpostaladdressformatter/string(from:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# string(from:)

*Instance Method*

Returns a formatted postal address.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
func string(from postalAddress: CNPostalAddress) -> String
```

## Parameters

- `postalAddress`: The postal address to format.

## Return Value

The formatted postal address.

## See Also

### Generating a formatted string

- [`string(from:style:)`](string(from_style_)~80bc24.md) — Returns a postal address as a string and formatted for the specified style.
