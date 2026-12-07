---
title: "displayedKeys"
path: /documentation/contactsui/cncontactpicker/displayedkeys
url: https://developer.apple.com/documentation/contactsui/cncontactpicker/displayedkeys
kind: property
module: Contacts UI
platforms: "macOS 10.11+"
---

# displayedKeys

*Instance Property*

The keys to be displayed when a contact is expanded.

**Availability:** macOS 10.11+

```swift
var displayedKeys: [String] { get set }
```

## Discussion

If no keys are provided, the picker selects contacts instead of values. For a list of possible keys, see [Contact Keys](../../contacts/contact-keys.md).

## See Also

### Related Documentation

- [`CNContact`](../../contacts/cncontact.md) — An immutable object that stores information about a single contact, such as the contact’s first name, phone numbers, and addresses.
