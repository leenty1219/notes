---
title: "CFUserNotificationGetResponseValue(_:_:_:)"
path: /documentation/corefoundation/cfusernotificationgetresponsevalue(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfusernotificationgetresponsevalue(_:_:_:)
kind: func
module: Core Foundation
platforms: "macOS 10.0+"
---

# CFUserNotificationGetResponseValue(_:_:_:)

*Function*

Extracts the values of the text fields from a dismissed notification dialog.

**Availability:** macOS 10.0+

```swift
func CFUserNotificationGetResponseValue(_ userNotification: CFUserNotification!, _ key: CFString!, _ idx: CFIndex) -> CFString!
```

## Parameters

- `userNotification`: The user notification to use.
- `key`: The dictionary key identifying the text fields to use. Currently, only [`kCFUserNotificationTextFieldValuesKey`](kcfusernotificationtextfieldvalueskey.md) is supported.
- `idx`: The index of the text field value to return. The index corresponds to the order in which text fields are listed in the [`kCFUserNotificationTextFieldTitlesKey`](kcfusernotificationtextfieldtitleskey.md) array in the user notification’s description dictionary.

## Return Value

The value of the text field identified by `key` and `idx`. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## See Also

### CFUserNotification Miscellaneous Functions

- [`CFUserNotificationCancel(_:)`](cfusernotificationcancel(__)~3f8aa0.md) — Cancels a user notification dialog.
- [`CFUserNotificationCheckBoxChecked(_:)`](cfusernotificationcheckboxchecked(__)~51deae.md) — Returns a flag used to set or test a checkbox’s state.
- [`CFUserNotificationCreate(_:_:_:_:_:)`](cfusernotificationcreate(__________)~c03328.md) — Creates a CFUserNotification object and displays its notification dialog on screen.
- [`CFUserNotificationCreateRunLoopSource(_:_:_:_:)`](cfusernotificationcreaterunloopsource(________)~772155.md) — Creates a run loop source for a user notification.
- [`CFUserNotificationDisplayAlert(_:_:_:_:_:_:_:_:_:_:_:)`](cfusernotificationdisplayalert(______________________)~a2c11d.md) — Displays a user notification dialog and waits for a user response.
- [`CFUserNotificationDisplayNotice(_:_:_:_:_:_:_:_:)`](cfusernotificationdisplaynotice(________________)~194929.md) — Displays a user notification dialog that does not need a user response.
- [`CFUserNotificationGetResponseDictionary(_:)`](cfusernotificationgetresponsedictionary(__)~d9ffbb.md) — Returns the dictionary containing all the text field values from a dismissed notification dialog.
- [`CFUserNotificationGetTypeID()`](cfusernotificationgettypeid().md) — Returns the type identifier for the `CFUserNotification` opaque type.
- [`CFUserNotificationPopUpSelection(_:)`](cfusernotificationpopupselection(__)~439fcf.md) — Returns a flag used to set the selected element of a pop-up menu.
- [`CFUserNotificationReceiveResponse(_:_:_:)`](cfusernotificationreceiveresponse(______)~746298.md) — Waits for the user to respond to a notification or for the notification to time out.
- [`CFUserNotificationSecureTextField(_:)`](cfusernotificationsecuretextfield(__)~8cf2cd.md) — Returns a flag used to set the secure state of a text field.
- [`CFUserNotificationUpdate(_:_:_:_:)`](cfusernotificationupdate(________)~91ab6d.md) — Updates a displayed user notification dialog with new user interface information.
