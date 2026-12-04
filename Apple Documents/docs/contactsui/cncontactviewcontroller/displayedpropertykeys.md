---
title: "displayedPropertyKeys"
path: /documentation/contactsui/cncontactviewcontroller/displayedpropertykeys
url: https://developer.apple.com/documentation/contactsui/cncontactviewcontroller/displayedpropertykeys
kind: property
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# displayedPropertyKeys

*Instance Property*

The contact property keys to display.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
var displayedPropertyKeys: [Any]? { get set }
```

## Discussion

If this property is not set, the view controller displays all properties.

## See Also

### Displaying Contact Properties

- [`contact`](contact.md) — The contact being displayed.
- [`alternateName`](alternatename.md) — The name to use if the contact has no display name.
- [`message`](message.md) — The message displayed under the name of the contact.
