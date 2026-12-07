---
title: "safariViewControllerDidFinish(_:)"
path: /documentation/safariservices/sfsafariviewcontrollerdelegate/safariviewcontrollerdidfinish(_:)
url: https://developer.apple.com/documentation/safariservices/sfsafariviewcontrollerdelegate/safariviewcontrollerdidfinish(_:)
kind: method
module: Safari Services
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+"
---

# safariViewControllerDidFinish(_:)

*Instance Method*

Tells the delegate that the user dismissed the view.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+

```swift
optional func safariViewControllerDidFinish(_ controller: SFSafariViewController)
```

## Parameters

- `controller`: The view controller.

## Discussion

You can perform any necessary cleanup here. The view controller is dismissed afterwards.

## See Also

### Working with the View Controller

- [`safariViewController(_:didCompleteInitialLoad:)`](safariviewcontroller(__didcompleteinitialload_)~7ea71d.md) — Tells the delegate that the initial URL load completed.
- [`safariViewController(_:activityItemsFor:title:)`](safariviewcontroller(__activityitemsfor_title_)~2ad005.md) — Tells the delegate that the user tapped an Action button.
- [`safariViewController(_:excludedActivityTypesFor:title:)`](safariviewcontroller(__excludedactivitytypesfor_title_)~9e9e72.md)
