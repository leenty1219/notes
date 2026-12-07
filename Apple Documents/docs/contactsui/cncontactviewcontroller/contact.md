---
title: "contact"
path: /documentation/contactsui/cncontactviewcontroller/contact
url: https://developer.apple.com/documentation/contactsui/cncontactviewcontroller/contact
kind: property
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# contact

*Instance Property*

The contact being displayed.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
var contact: CNContact { get }
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

```swift
@NSCopying var contact: CNContact? { get set }
```
*Platforms: macOS*

## See Also

### Displaying Contact Properties

- [`alternateName`](alternatename.md) — The name to use if the contact has no display name.
- [`message`](message.md) — The message displayed under the name of the contact.
- [`displayedPropertyKeys`](displayedpropertykeys.md) — The contact property keys to display.
