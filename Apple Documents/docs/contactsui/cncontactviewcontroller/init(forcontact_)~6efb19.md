---
title: "init(forContact:)"
path: /documentation/contactsui/cncontactviewcontroller/init(forcontact:)
url: https://developer.apple.com/documentation/contactsui/cncontactviewcontroller/init(forcontact:)
kind: init
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# init(forContact:)

*Initializer*

Initializes a view controller for an existing contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
convenience init(forContact contact: CNContact)
```

## Parameters

- `contact`: The existing contact.

## Return Value

A newly initialized [`CNContactViewController`](../cncontactviewcontroller.md) object.

## Discussion

This view controller initializes the customized behavior and appearance of [`CNContactViewController`](../cncontactviewcontroller.md) for a contact.

## See Also

### Creating the Contact Viewer

- [`init(for:)`](init(for_)~a03a81.md) — Initializes a view controller for an existing contact.
- [`init(forUnknownContact:)`](init(forunknowncontact_)~451dda.md) — Initializes a view controller for an unknown contact.
- [`init(forNewContact:)`](init(fornewcontact_)~89c184.md) — Initializes a view controller for a new contact.
