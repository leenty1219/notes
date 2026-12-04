---
title: "safariViewController(_:didCompleteInitialLoad:)"
path: /documentation/safariservices/sfsafariviewcontrollerdelegate/safariviewcontroller(_:didcompleteinitialload:)
url: https://developer.apple.com/documentation/safariservices/sfsafariviewcontrollerdelegate/safariviewcontroller(_:didcompleteinitialload:)
kind: method
module: Safari Services
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+"
---

# safariViewController(_:didCompleteInitialLoad:)

*Instance Method*

Tells the delegate that the initial URL load completed.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+

```swift
optional func safariViewController(_ controller: SFSafariViewController, didCompleteInitialLoad didLoadSuccessfully: Bool)
```

## Parameters

- `controller`: The view controller.
- `didLoadSuccessfully`: [`true`](../../swift/true.md) if loading completed successfully; otherwise, [`false`](../../swift/false.md).

## Discussion

This method is invoked when [`SFSafariViewController`](../sfsafariviewcontroller.md) completes the loading of the URL that you pass to its initializer. The method is not invoked for any subsequent page loads in the same [`SFSafariViewController`](../sfsafariviewcontroller.md) instance.

## See Also

### Working with the View Controller

- [`safariViewController(_:activityItemsFor:title:)`](safariviewcontroller(__activityitemsfor_title_)~2ad005.md) — Tells the delegate that the user tapped an Action button.
- [`safariViewControllerDidFinish(_:)`](safariviewcontrollerdidfinish(__)~ef6b04.md) — Tells the delegate that the user dismissed the view.
- [`safariViewController(_:excludedActivityTypesFor:title:)`](safariviewcontroller(__excludedactivitytypesfor_title_)~9e9e72.md)
