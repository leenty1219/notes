---
title: "ContactAccessButton.Caption"
path: /documentation/contactsui/contactaccessbutton/caption
url: https://developer.apple.com/documentation/contactsui/contactaccessbutton/caption
kind: enum
module: Contacts UI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+"
---

# ContactAccessButton.Caption

*Enumeration*

A list of access options to display in the contact access button when matching a contact’s name.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+

```swift
enum Caption
```

## Overview

Set the caption of a contact access button with the view modifier [`contactAccessButtonCaption(_:)`](../../swiftui/view/contactaccessbuttoncaption(__)~bf8bd9.md). When the query produces a single result, the content access button shows the the caption under the matching contact name. For example, a search for `Anne` could show a button that displays the matching name “Anne Johnson” with a caption line of “annejohnson1@icloud.com” when the caption type is [`ContactAccessButton.Caption.email`](caption/email.md).

## Topics

### Caption options

- [`ContactAccessButton.Caption.defaultText`](caption/defaulttext.md) — A caption option that displays a default value.
- [`ContactAccessButton.Caption.email`](caption/email.md) — A caption option that displays an email address for the contact.
- [`ContactAccessButton.Caption.phone`](caption/phone.md) — A caption option that displays a phone number for the contact.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
