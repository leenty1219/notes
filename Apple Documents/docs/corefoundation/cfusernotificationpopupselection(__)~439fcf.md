---
title: "CFUserNotificationPopUpSelection(_:)"
path: /documentation/corefoundation/cfusernotificationpopupselection(_:)
url: https://developer.apple.com/documentation/corefoundation/cfusernotificationpopupselection(_:)
kind: func
module: Core Foundation
platforms: "macOS 10.0+"
---

# CFUserNotificationPopUpSelection(_:)

*Function*

Returns a flag used to set the selected element of a pop-up menu.

**Availability:** macOS 10.0+

```swift
func CFUserNotificationPopUpSelection(_ n: CFIndex) -> CFOptionFlags
```

## Parameters

- `n`: The index of the pop-up menu element to select. The index corresponds to the order in which the pop-up menu elements are listed in the [`kCFUserNotificationPopUpTitlesKey`](kcfusernotificationpopuptitleskey.md) array of the user notification’s description dictionary. `idx` must be in the range `0` to `255`.

## Return Value

A flag that can be used to set the selected element of a pop-up menu when creating a user notification with [`CFUserNotificationCreate(_:_:_:_:_:)`](cfusernotificationcreate(__________)~c03328.md).

## See Also

### CFUserNotification Miscellaneous Functions

- [`CFUserNotificationCancel(_:)`](cfusernotificationcancel(__)~3f8aa0.md) — Cancels a user notification dialog.
- [`CFUserNotificationCheckBoxChecked(_:)`](cfusernotificationcheckboxchecked(__)~51deae.md) — Returns a flag used to set or test a checkbox’s state.
- [`CFUserNotificationCreate(_:_:_:_:_:)`](cfusernotificationcreate(__________)~c03328.md) — Creates a CFUserNotification object and displays its notification dialog on screen.
- [`CFUserNotificationCreateRunLoopSource(_:_:_:_:)`](cfusernotificationcreaterunloopsource(________)~772155.md) — Creates a run loop source for a user notification.
- [`CFUserNotificationDisplayAlert(_:_:_:_:_:_:_:_:_:_:_:)`](cfusernotificationdisplayalert(______________________)~a2c11d.md) — Displays a user notification dialog and waits for a user response.
- [`CFUserNotificationDisplayNotice(_:_:_:_:_:_:_:_:)`](cfusernotificationdisplaynotice(________________)~194929.md) — Displays a user notification dialog that does not need a user response.
- [`CFUserNotificationGetResponseDictionary(_:)`](cfusernotificationgetresponsedictionary(__)~d9ffbb.md) — Returns the dictionary containing all the text field values from a dismissed notification dialog.
- [`CFUserNotificationGetResponseValue(_:_:_:)`](cfusernotificationgetresponsevalue(______)~cbb818.md) — Extracts the values of the text fields from a dismissed notification dialog.
- [`CFUserNotificationGetTypeID()`](cfusernotificationgettypeid().md) — Returns the type identifier for the `CFUserNotification` opaque type.
- [`CFUserNotificationReceiveResponse(_:_:_:)`](cfusernotificationreceiveresponse(______)~746298.md) — Waits for the user to respond to a notification or for the notification to time out.
- [`CFUserNotificationSecureTextField(_:)`](cfusernotificationsecuretextfield(__)~8cf2cd.md) — Returns a flag used to set the secure state of a text field.
- [`CFUserNotificationUpdate(_:_:_:_:)`](cfusernotificationupdate(________)~91ab6d.md) — Updates a displayed user notification dialog with new user interface information.
