---
title: "string(from:style:)"
path: /documentation/contacts/cnpostaladdressformatter/string(from:style:)
url: https://developer.apple.com/documentation/contacts/cnpostaladdressformatter/string(from:style:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# string(from:style:)

*Type Method*

Returns a postal address as a string and formatted for the specified style.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class func string(from postalAddress: CNPostalAddress, style: CNPostalAddressFormatterStyle) -> String
```

## Parameters

- `postalAddress`: The postal address to format.
- `style`: The postal formatting style to use. For a list of possible values, see [`CNPostalAddressFormatterStyle`](../cnpostaladdressformatterstyle.md).

## Return Value

The formatted postal address.

## See Also

### Generating a formatted string

- [`string(from:)`](string(from_)~d8553b.md) — Returns a formatted postal address.
