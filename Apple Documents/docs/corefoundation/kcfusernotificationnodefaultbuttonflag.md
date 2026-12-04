---
title: "kCFUserNotificationNoDefaultButtonFlag"
path: /documentation/corefoundation/kcfusernotificationnodefaultbuttonflag
url: https://developer.apple.com/documentation/corefoundation/kcfusernotificationnodefaultbuttonflag
kind: var
module: Core Foundation
platforms: "macOS 10.0+"
---

# kCFUserNotificationNoDefaultButtonFlag

*Global Variable*

Displays the dialog without the default, alternate, or other buttons.

**Availability:** macOS 10.0+

```swift
var kCFUserNotificationNoDefaultButtonFlag: CFOptionFlags { get }
```

## Discussion

The dialog remains on screen until it times out or you cancel it with [`CFUserNotificationCancel(_:)`](cfusernotificationcancel(__)~3f8aa0.md). If you provide a title for the default button in the user notification’s description dictionary, this flag is ignored and buttons show up normally.

## See Also

### Constants

- [`kCFUserNotificationUseRadioButtonsFlag`](kcfusernotificationuseradiobuttonsflag.md) — Creates a group of radio buttons instead of checkboxes for the elements in the [`kCFUserNotificationCheckBoxTitlesKey`](kcfusernotificationcheckboxtitleskey.md) array in the user notification’s description dictionary.
