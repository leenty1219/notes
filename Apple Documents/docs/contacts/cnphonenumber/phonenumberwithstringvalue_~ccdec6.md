---
title: "phoneNumberWithStringValue:"
path: /documentation/contacts/cnphonenumber/phonenumberwithstringvalue:
url: https://developer.apple.com/documentation/contacts/cnphonenumber/phonenumberwithstringvalue:
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# phoneNumberWithStringValue:

*Type Method*

Returns a new phone number object initialized with the specified phone number string.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) phoneNumberWithStringValue:(NSString *) stringValue;
```

## Parameters

- `stringValue`: A string value with which to initialize phone number object.

## Return Value

A newly initialize the phone number object.

## Discussion

This is a convenience class method that provides the same functionality as [`init(stringValue:)`](init(stringvalue_)~1ef06f.md). This method returns `nil` when the value of  `stringValue` is `nil`.

## See Also

### Creating a Phone Number Object

- [`init(stringValue:)`](init(stringvalue_)~1ef06f.md) — Returns a new phone number object initialized with the specified phone number string.
