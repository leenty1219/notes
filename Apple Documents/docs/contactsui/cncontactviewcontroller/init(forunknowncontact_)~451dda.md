---
title: "init(forUnknownContact:)"
path: /documentation/contactsui/cncontactviewcontroller/init(forunknowncontact:)
url: https://developer.apple.com/documentation/contactsui/cncontactviewcontroller/init(forunknowncontact:)
kind: init
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# init(forUnknownContact:)

*Initializer*

Initializes a view controller for an unknown contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
convenience init(forUnknownContact contact: CNContact)
```

## Parameters

- `contact`: The contact to be displayed.

## Return Value

A newly initialized [`CNContactViewController`](../cncontactviewcontroller.md) object.

## Discussion

This view controller initializes the customized behavior and appearance of [`CNContactViewController`](../cncontactviewcontroller.md) for an unknown contact.

## See Also

### Creating the Contact Viewer

- [`init(for:)`](init(for_)~a03a81.md) — Initializes a view controller for an existing contact.
- [`init(forContact:)`](init(forcontact_)~6efb19.md) — Initializes a view controller for an existing contact.
- [`init(forNewContact:)`](init(fornewcontact_)~89c184.md) — Initializes a view controller for a new contact.
