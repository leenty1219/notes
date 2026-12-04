---
title: "NSPreferencePaneUpdateHelpMenu"
path: /documentation/foundation/nsnotification/name-swift.struct/nspreferencepaneupdatehelpmenu
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/nspreferencepaneupdatehelpmenu
kind: property
module: Foundation
platforms: "macOS 10.0+"
---

# NSPreferencePaneUpdateHelpMenu

*Type Property*

Notifies observers that your help menu content changed.

**Availability:** macOS 10.0+

```swift
static let NSPreferencePaneUpdateHelpMenu: NSNotification.Name
```

## Discussion

The object of the notification is an array of dictionaries containing the new help menu contents.

## See Also

### PreferencePanes

- [`NSPreferencePaneCancelUnselect`](nspreferencepanecancelunselect.md) — Notifies observers that the preference pane should not be deselected.
- [`NSPreferencePaneDoUnselect`](nspreferencepanedounselect.md) — Notifies observers that the preference pane may be deselected.
- [`NSPreferencePaneSwitchToPane`](nspreferencepaneswitchtopane.md) — Notifies observers that the user selected a new preference pane.
- [`NSPreferencePrefPaneIsAvailable`](nspreferenceprefpaneisavailable.md) — Notifies observers that the system preferences app is available to display your preferences.
