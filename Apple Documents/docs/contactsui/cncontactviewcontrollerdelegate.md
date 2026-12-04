---
title: "CNContactViewControllerDelegate"
path: /documentation/contactsui/cncontactviewcontrollerdelegate
url: https://developer.apple.com/documentation/contactsui/cncontactviewcontrollerdelegate
kind: protocol
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# CNContactViewControllerDelegate

*Protocol*

Methods you use to respond to user interactions with a contact view controller.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
protocol CNContactViewControllerDelegate : NSObjectProtocol
```

## Overview

Implement the methods of this protocol and assign the resulting object to the [`delegate`](cncontactviewcontroller/delegate.md) property of a `CNContactViewController` object.

## Topics

### Responding to User Events

- [`contactViewController(_:shouldPerformDefaultActionFor:)`](cncontactviewcontrollerdelegate/contactviewcontroller(__shouldperformdefaultactionfor_)~846171.md) — Called when the user selects a property.
- [`contactViewController(_:didCompleteWith:)`](cncontactviewcontrollerdelegate/contactviewcontroller(__didcompletewith_)~7c9fed.md) — Called when the view has been presented.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Handling Interactions with the Interface

- [`delegate`](cncontactviewcontroller/delegate.md) — The delegate to be notified.
