---
title: "nameOrder(for:)"
path: /documentation/contacts/cncontactformatter/nameorder(for:)
url: https://developer.apple.com/documentation/contacts/cncontactformatter/nameorder(for:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# nameOrder(for:)

*Type Method*

Returns the display name order.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class func nameOrder(for contact: CNContact) -> CNContactDisplayNameOrder
```

## Parameters

- `contact`: The contact whose name is to be formatted.

## Return Value

The display order to use when combining the given name and family name components.

## Discussion

For more information about display name orders, see [`CNContactDisplayNameOrder`](../cncontactdisplaynameorder.md).

## See Also

### Getting format information

- [`delimiter(for:)`](delimiter(for_)~ff70af.md) — Returns the delimiter to use between name components.
- [`CNContactDisplayNameOrder`](../cncontactdisplaynameorder.md) — The formatting orders for contact names component.
