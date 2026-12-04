---
title: "safariViewController(_:activityItemsFor:title:)"
path: /documentation/safariservices/sfsafariviewcontrollerdelegate/safariviewcontroller(_:activityitemsfor:title:)
url: https://developer.apple.com/documentation/safariservices/sfsafariviewcontrollerdelegate/safariviewcontroller(_:activityitemsfor:title:)
kind: method
module: Safari Services
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+"
---

# safariViewController(_:activityItemsFor:title:)

*Instance Method*

Tells the delegate that the user tapped an Action button.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+

```swift
optional func safariViewController(_ controller: SFSafariViewController, activityItemsFor URL: URL, title: String?) -> [UIActivity]
```

## Parameters

- `controller`: The view controller.
- `URL`: The URL of the web page that was active when the Action button was tapped.
- `title`: The title of the web page.

## Return Value

An array of application-specific services you have chosen to include in the [`UIActivityViewController`](../../uikit/uiactivityviewcontroller.md) object.

## Discussion

The view controller calls this method when the view is about to show an activity view controller. Your delegate can provide unique, application-specific services (such as a social media service) to be included with the system-provided sharing services. See [`UIActivity`](../../uikit/uiactivity.md).

## See Also

### Working with the View Controller

- [`safariViewController(_:didCompleteInitialLoad:)`](safariviewcontroller(__didcompleteinitialload_)~7ea71d.md) — Tells the delegate that the initial URL load completed.
- [`safariViewControllerDidFinish(_:)`](safariviewcontrollerdidfinish(__)~ef6b04.md) — Tells the delegate that the user dismissed the view.
- [`safariViewController(_:excludedActivityTypesFor:title:)`](safariviewcontroller(__excludedactivitytypesfor_title_)~9e9e72.md)
