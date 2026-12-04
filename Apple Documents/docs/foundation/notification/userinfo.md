---
title: "userInfo"
path: /documentation/foundation/notification/userinfo
url: https://developer.apple.com/documentation/foundation/notification/userinfo
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# userInfo

*Instance Property*

Storage for values or objects related to this notification.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var userInfo: [AnyHashable : Any]?
```

## Discussion

The user information dictionary stores any additional objects that objects receiving the notification might use.

For example, in AppKit, [`NSControl`](../../appkit/nscontrol.md) objects post the [`textDidChangeNotification`](../../appkit/nscontrol/textdidchangenotification.md) whenever the field editor (an [`NSText`](../../appkit/nstext.md) object) changes text inside the `NSControl`. This notification provides the `NSControl` object as the notification’s associated object. In order to provide access to the field editor, the `NSControl` object posting the notification adds the field editor to the notification’s user information dictionary. Objects receiving the notification can access the field editor and the `NSControl` object posting the notification as follows:

```swift
func controlTextDidChange(_ notification: Notification) 
{
    if let fieldEditor = notification.userInfo?["NSFieldEditor"] as? NSText,
        let postingObject = notification.object as? NSControl
    {
        // work with the field editor and posting object
    }
}
```

## See Also

### Getting Notification Information

- [`name`](name-swift.property.md) — A tag identifying the notification.
- [`object`](object.md) — An object that the poster wishes to send to observers.
