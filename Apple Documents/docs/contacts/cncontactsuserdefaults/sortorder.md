---
title: "sortOrder"
path: /documentation/contacts/cncontactsuserdefaults/sortorder
url: https://developer.apple.com/documentation/contacts/cncontactsuserdefaults/sortorder
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# sortOrder

*Instance Property*

Default sorting order by name.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var sortOrder: CNContactSortOrder { get }
```

## Discussion

Sort order is determined by the operating system’s configured language or overridden by the user.

## See Also

### Getting the Default Values

- [`countryCode`](countrycode.md) — An ISO country code.
