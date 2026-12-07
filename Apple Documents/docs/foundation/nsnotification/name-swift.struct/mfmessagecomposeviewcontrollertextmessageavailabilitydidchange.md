---
title: "MFMessageComposeViewControllerTextMessageAvailabilityDidChange"
path: /documentation/foundation/nsnotification/name-swift.struct/mfmessagecomposeviewcontrollertextmessageavailabilitydidchange
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/mfmessagecomposeviewcontrollertextmessageavailabilitydidchange
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# MFMessageComposeViewControllerTextMessageAvailabilityDidChange

*Type Property*

Posted when the current device’s ability to send text messages changes.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
static let MFMessageComposeViewControllerTextMessageAvailabilityDidChange: NSNotification.Name
```

## Discussion

The system posts this notification when the value [`canSendText()`](../../../messageui/mfmessagecomposeviewcontroller/cansendtext().md) returns has changed.

Upon receiving this notification, query its `userInfo` dictionary with the [`MFMessageComposeViewControllerTextMessageAvailabilityKey`](../../../messageui/mfmessagecomposeviewcontrollertextmessageavailabilitykey.md) key. If the availability of text message sending has changed, your app should invalidate caches and update its user interface as appropriate.

## See Also

### MessageUI

- [`MFMessageComposeViewControllerTextMessageAvailabilityDidChange`](mfmessagecomposeviewcontrollertextmessageavailabilitydidchange.md) — Posted when the current device’s ability to send text messages changes.
