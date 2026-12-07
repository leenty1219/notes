---
title: "sessionSendsLaunchEvents"
path: /documentation/foundation/urlsessionconfiguration/sessionsendslaunchevents
url: https://developer.apple.com/documentation/foundation/urlsessionconfiguration/sessionsendslaunchevents
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 11.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sessionSendsLaunchEvents

*Instance Property*

A Boolean value that indicates whether the app should be resumed or launched in the background when transfers finish.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 11.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var sessionSendsLaunchEvents: Bool { get set }
```

## Mentioned in

- [Downloading files in the background](../downloading-files-in-the-background.md)

## Discussion

For configuration objects created using the [`background(withIdentifier:)`](background(withidentifier_)~16a9fd.md) method, you can use this property to control the launching behavior for an iOS app. This property is ignored for configuration objects created using other methods.

The default value of this property is [`true`](../../swift/true.md). When the value of this property is [`true`](../../swift/true.md), the system automatically wakes up or launches the iOS app in the background when the session’s tasks finish or require authentication. At that time, the system calls the app delegate’s [`application(_:handleEventsForBackgroundURLSession:completionHandler:)`](../../uikit/uiapplicationdelegate/application(__handleeventsforbackgroundurlsession_completionhandler_)~db3312.md) method, providing it with the identifier of the session that needs attention. If your app had to be relaunched, you can use that identifier to create a new configuration and session object capable of servicing the tasks.

## See Also

### Supporting background transfers

- [`isDiscretionary`](isdiscretionary.md) — A Boolean value that determines whether background tasks can be scheduled at the discretion of the system for optimal performance.
- [`shouldUseExtendedBackgroundIdleMode`](shoulduseextendedbackgroundidlemode.md) — A Boolean value that indicates whether TCP connections should be kept open when the app moves to the background. *(deprecated)*
