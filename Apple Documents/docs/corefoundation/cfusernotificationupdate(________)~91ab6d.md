---
title: "CFUserNotificationUpdate(_:_:_:_:)"
path: /documentation/corefoundation/cfusernotificationupdate(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfusernotificationupdate(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "macOS 10.0+"
---

# CFUserNotificationUpdate(_:_:_:_:)

*Function*

Updates a displayed user notification dialog with new user interface information.

**Availability:** macOS 10.0+

```swift
func CFUserNotificationUpdate(_ userNotification: CFUserNotification!, _ timeout: CFTimeInterval, _ flags: CFOptionFlags, _ dictionary: CFDictionary!) -> Int32
```

## Parameters

- `userNotification`: The user notification to update.
- `timeout`: The new timeout value for the dialog.
- `flags`: A set of flags describing the type of notification to display. See [`CFUserNotificationCreate(_:_:_:_:_:)`](cfusernotificationcreate(__________)~c03328.md) for details.
- `dictionary`: A description of the elements to display in the notification dialog. The possible keys are listed in [Dialog Description Keys](dialog-description-keys.md).

## Return Value

`0` if the cancel was successful; a non-`0` value otherwise.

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
- [`CFUserNotificationPopUpSelection(_:)`](cfusernotificationpopupselection(__)~439fcf.md) — Returns a flag used to set the selected element of a pop-up menu.
- [`CFUserNotificationReceiveResponse(_:_:_:)`](cfusernotificationreceiveresponse(______)~746298.md) — Waits for the user to respond to a notification or for the notification to time out.
- [`CFUserNotificationSecureTextField(_:)`](cfusernotificationsecuretextfield(__)~8cf2cd.md) — Returns a flag used to set the secure state of a text field.
