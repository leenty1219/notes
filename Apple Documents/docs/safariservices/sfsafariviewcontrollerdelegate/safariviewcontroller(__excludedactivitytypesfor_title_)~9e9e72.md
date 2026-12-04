---
title: "safariViewController(_:excludedActivityTypesFor:title:)"
path: /documentation/safariservices/sfsafariviewcontrollerdelegate/safariviewcontroller(_:excludedactivitytypesfor:title:)
url: https://developer.apple.com/documentation/safariservices/sfsafariviewcontrollerdelegate/safariviewcontroller(_:excludedactivitytypesfor:title:)
kind: method
module: Safari Services
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# safariViewController(_:excludedActivityTypesFor:title:)

*Instance Method*

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
optional func safariViewController(_ controller: SFSafariViewController, excludedActivityTypesFor URL: URL, title: String?) -> [UIActivity.ActivityType]
```

## See Also

### Working with the View Controller

- [`safariViewController(_:didCompleteInitialLoad:)`](safariviewcontroller(__didcompleteinitialload_)~7ea71d.md) — Tells the delegate that the initial URL load completed.
- [`safariViewController(_:activityItemsFor:title:)`](safariviewcontroller(__activityitemsfor_title_)~2ad005.md) — Tells the delegate that the user tapped an Action button.
- [`safariViewControllerDidFinish(_:)`](safariviewcontrollerdidfinish(__)~ef6b04.md) — Tells the delegate that the user dismissed the view.
