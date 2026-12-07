---
title: "CFUserNotificationCreate(_:_:_:_:_:)"
path: /documentation/corefoundation/cfusernotificationcreate(_:_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfusernotificationcreate(_:_:_:_:_:)
kind: func
module: Core Foundation
platforms: "macOS 10.0+"
---

# CFUserNotificationCreate(_:_:_:_:_:)

*Function*

Creates a CFUserNotification object and displays its notification dialog on screen.

**Availability:** macOS 10.0+

```swift
func CFUserNotificationCreate(_ allocator: CFAllocator!, _ timeout: CFTimeInterval, _ flags: CFOptionFlags, _ error: UnsafeMutablePointer<Int32>!, _ dictionary: CFDictionary!) -> CFUserNotification!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `timeout`: The time to wait before the notification dialog dismisses itself if the user does not respond. If `0`, the notification never times out.
- `flags`: A set of flags describing the type of notification to display. These flags specify an alert level for the notification (see [Alert Levels](1534483-alert-levels.md)), determine whether radio buttons or checkboxes are to be used (see [Button Flags](1534481-button-flags.md)), specify which, if any, of these buttons are checked by default (see [`CFUserNotificationCheckBoxChecked(_:)`](cfusernotificationcheckboxchecked(__)~51deae.md)), specify whether any of the text fields are to be secure text fields (see [`CFUserNotificationSecureTextField(_:)`](cfusernotificationsecuretextfield(__)~8cf2cd.md)), and determine which element of a pop-up menu, if present, should be selected by default (see [`CFUserNotificationPopUpSelection(_:)`](cfusernotificationpopupselection(__)~439fcf.md)). Combine these flags together by performing a bitwise-OR operation with all the individual flags.
- `error`: On return contains an integer error code. If `0`, the user notification was successfully created and displayed.
- `dictionary`: A description of the elements to display in the notification dialog. The possible keys are listed in [Dialog Description Keys](dialog-description-keys.md). The dictionary must contain a value for the key [`kCFUserNotificationAlertHeaderKey`](kcfusernotificationalertheaderkey.md), but the other keys are optional.

## Return Value

The new CFUserNotification object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### CFUserNotification Miscellaneous Functions

- [`CFUserNotificationCancel(_:)`](cfusernotificationcancel(__)~3f8aa0.md) — Cancels a user notification dialog.
- [`CFUserNotificationCheckBoxChecked(_:)`](cfusernotificationcheckboxchecked(__)~51deae.md) — Returns a flag used to set or test a checkbox’s state.
- [`CFUserNotificationCreateRunLoopSource(_:_:_:_:)`](cfusernotificationcreaterunloopsource(________)~772155.md) — Creates a run loop source for a user notification.
- [`CFUserNotificationDisplayAlert(_:_:_:_:_:_:_:_:_:_:_:)`](cfusernotificationdisplayalert(______________________)~a2c11d.md) — Displays a user notification dialog and waits for a user response.
- [`CFUserNotificationDisplayNotice(_:_:_:_:_:_:_:_:)`](cfusernotificationdisplaynotice(________________)~194929.md) — Displays a user notification dialog that does not need a user response.
- [`CFUserNotificationGetResponseDictionary(_:)`](cfusernotificationgetresponsedictionary(__)~d9ffbb.md) — Returns the dictionary containing all the text field values from a dismissed notification dialog.
- [`CFUserNotificationGetResponseValue(_:_:_:)`](cfusernotificationgetresponsevalue(______)~cbb818.md) — Extracts the values of the text fields from a dismissed notification dialog.
- [`CFUserNotificationGetTypeID()`](cfusernotificationgettypeid().md) — Returns the type identifier for the `CFUserNotification` opaque type.
- [`CFUserNotificationPopUpSelection(_:)`](cfusernotificationpopupselection(__)~439fcf.md) — Returns a flag used to set the selected element of a pop-up menu.
- [`CFUserNotificationReceiveResponse(_:_:_:)`](cfusernotificationreceiveresponse(______)~746298.md) — Waits for the user to respond to a notification or for the notification to time out.
- [`CFUserNotificationSecureTextField(_:)`](cfusernotificationsecuretextfield(__)~8cf2cd.md) — Returns a flag used to set the secure state of a text field.
- [`CFUserNotificationUpdate(_:_:_:_:)`](cfusernotificationupdate(________)~91ab6d.md) — Updates a displayed user notification dialog with new user interface information.
