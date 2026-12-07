---
title: "CNPostalAddressLocalizedPropertyNameAttribute"
path: /documentation/contacts/cnpostaladdresslocalizedpropertynameattribute
url: https://developer.apple.com/documentation/contacts/cnpostaladdresslocalizedpropertynameattribute
kind: var
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNPostalAddressLocalizedPropertyNameAttribute

*Global Variable*

An attribute that identifies the localized property of postal address.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
let CNPostalAddressLocalizedPropertyNameAttribute: String
```

## Discussion

This constant is a key in the attributed string whose value is a localized version of the CNPostalAddress property key. This label takes a string value.

## See Also

### Generating a formatted attributed string

- [`attributedString(from:withDefaultAttributes:)`](cnpostaladdressformatter/attributedstring(from_withdefaultattributes_)~6fd9e9.md) — Returns a formatted postal address as an attributed string.
- [`attributedString(from:style:withDefaultAttributes:)`](cnpostaladdressformatter/attributedstring(from_style_withdefaultattributes_)~4f4f26.md) — Returns a postal address as an attributed string and formatted for the specified style.
- [`CNPostalAddressPropertyAttribute`](cnpostaladdresspropertyattribute.md) — An attribute that identifies the purpose of a range of characters in an attributed string.
