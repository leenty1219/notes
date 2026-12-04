---
title: "predicateForEnablingContact"
path: /documentation/contactsui/cncontactpickerviewcontroller/predicateforenablingcontact
url: https://developer.apple.com/documentation/contactsui/cncontactpickerviewcontroller/predicateforenablingcontact
kind: property
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# predicateForEnablingContact

*Instance Property*

A predicate to determine the contact selectability in the list of contacts.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
@NSCopying var predicateForEnablingContact: NSPredicate? { get set }
```

## Discussion

You can set a value for this property to determine which contact should become selectable, such as `emailAddresses.@count > 0` to enable all the contacts that have an email address to become selectable. If no predicate is set for this property, all contacts become selectable. To learn about predicate syntax, see [`NSPredicate`](../../foundation/nspredicate.md).

## See Also

### Predicates For Selecting Contacts

- [`predicateForSelectionOfContact`](predicateforselectionofcontact.md) — A predicate to control the return of the selected contact.
- [`predicateForSelectionOfProperty`](predicateforselectionofproperty.md) — A predicate to control the properties of the selected contact.
