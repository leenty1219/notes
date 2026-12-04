---
title: "CNPostalAddressPropertyAttribute"
path: /documentation/contacts/cnpostaladdresspropertyattribute
url: https://developer.apple.com/documentation/contacts/cnpostaladdresspropertyattribute
kind: var
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNPostalAddressPropertyAttribute

*Global Variable*

An attribute that identifies the purpose of a range of characters in an attributed string.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
let CNPostalAddressPropertyAttribute: String
```

## Discussion

The value of this key is a string constant that specifies the meaning of the range of characters. For example, the value is [`CNPostalAddressCityKey`](cnpostaladdresscitykey.md) when the characters specify the city portion of the address.

## See Also

### Generating a formatted attributed string

- [`attributedString(from:withDefaultAttributes:)`](cnpostaladdressformatter/attributedstring(from_withdefaultattributes_)~6fd9e9.md) — Returns a formatted postal address as an attributed string.
- [`attributedString(from:style:withDefaultAttributes:)`](cnpostaladdressformatter/attributedstring(from_style_withdefaultattributes_)~4f4f26.md) — Returns a postal address as an attributed string and formatted for the specified style.
- [`CNPostalAddressLocalizedPropertyNameAttribute`](cnpostaladdresslocalizedpropertynameattribute.md) — An attribute that identifies the localized property of postal address.
