---
title: "delimiter(for:)"
path: /documentation/contacts/cncontactformatter/delimiter(for:)
url: https://developer.apple.com/documentation/contacts/cncontactformatter/delimiter(for:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# delimiter(for:)

*Type Method*

Returns the delimiter to use between name components.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class func delimiter(for contact: CNContact) -> String
```

## Parameters

- `contact`: The contact whose name is to be formatted.

## Return Value

The delimiter to use between name components.

## Discussion

If `contact` is `nil`, or if it has no first name, middle name, or last name, this method returns an empty string.

## See Also

### Getting format information

- [`nameOrder(for:)`](nameorder(for_)~571040.md) — Returns the display name order.
- [`CNContactDisplayNameOrder`](../cncontactdisplaynameorder.md) — The formatting orders for contact names component.
