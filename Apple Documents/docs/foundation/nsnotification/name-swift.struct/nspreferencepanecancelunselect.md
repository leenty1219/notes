---
title: "NSPreferencePaneCancelUnselect"
path: /documentation/foundation/nsnotification/name-swift.struct/nspreferencepanecancelunselect
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/nspreferencepanecancelunselect
kind: property
module: Foundation
platforms: "macOS 10.0+"
---

# NSPreferencePaneCancelUnselect

*Type Property*

Notifies observers that the preference pane should not be deselected.

**Availability:** macOS 10.0+

```swift
static let NSPreferencePaneCancelUnselect: NSNotification.Name
```

## Discussion

Posted when [`reply(toShouldUnselect:)`](../../../preferencepanes/nspreferencepane/reply(toshouldunselect_)~df96b0.md) is invoked with an argument of [`false`](../../../swift/false.md) after [`shouldUnselect`](../../../preferencepanes/nspreferencepane/shouldunselect.md) has returned a value of [`NSPreferencePaneUnselectReply.unselectLater`](../../../preferencepanes/nspreferencepaneunselectreply/unselectlater.md).

## See Also

### PreferencePanes

- [`NSPreferencePaneDoUnselect`](nspreferencepanedounselect.md) — Notifies observers that the preference pane may be deselected.
- [`NSPreferencePaneSwitchToPane`](nspreferencepaneswitchtopane.md) — Notifies observers that the user selected a new preference pane.
- [`NSPreferencePaneUpdateHelpMenu`](nspreferencepaneupdatehelpmenu.md) — Notifies observers that your help menu content changed.
- [`NSPreferencePrefPaneIsAvailable`](nspreferenceprefpaneisavailable.md) — Notifies observers that the system preferences app is available to display your preferences.
