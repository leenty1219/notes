---
title: "contactViewController(_:shouldPerformDefaultActionFor:)"
path: /documentation/contactsui/cncontactviewcontrollerdelegate/contactviewcontroller(_:shouldperformdefaultactionfor:)
url: https://developer.apple.com/documentation/contactsui/cncontactviewcontrollerdelegate/contactviewcontroller(_:shouldperformdefaultactionfor:)
kind: method
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# contactViewController(_:shouldPerformDefaultActionFor:)

*Instance Method*

Called when the user selects a property.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
optional func contactViewController(_ viewController: CNContactViewController, shouldPerformDefaultActionFor property: CNContactProperty) -> Bool
```

## Parameters

- `viewController`: The view controller presenting the contact.
- `property`: The property ([`CNContactProperty`](../../contacts/cncontactproperty.md)) selected by the user.

## Return Value

[`true`](../../swift/true.md) to call the default action performed for the property, otherwise return [`false`](../../swift/false.md).

## Discussion

Implement this method to determine the resulting behavior when a property is selected. Return [`false`](../../swift/false.md) if you do not want anything to be done or if you are handling the actions yourself.

## See Also

### Responding to User Events

- [`contactViewController(_:didCompleteWith:)`](contactviewcontroller(__didcompletewith_)~7c9fed.md) — Called when the view has been presented.
