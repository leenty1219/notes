---
title: "getWebAppManifest(completionHandler:)"
path: /documentation/safariservices/sfaddtohomescreenactivityitem/getwebappmanifest(completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfaddtohomescreenactivityitem/getwebappmanifest(completionhandler:)
kind: method
module: Safari Services
platforms: "iOS 17.5+ (deprecated 27.2), iPadOS 17.5+ (deprecated 27.2), Mac Catalyst 17.5+ (deprecated 27.2), visionOS 1.2+ (deprecated 27.2)"
---

# getWebAppManifest(completionHandler:)

*Instance Method*

Provides the web app’s manifest to the system, if the bookmark represents a web app.

**Availability:** iOS 17.5+ (deprecated 27.2), iPadOS 17.5+ (deprecated 27.2), Mac Catalyst 17.5+ (deprecated 27.2), visionOS 1.2+ (deprecated 27.2)

```swift
optional func getWebAppManifest(completionHandler: @escaping @Sendable (BEWebAppManifest?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

```swift
optional func webAppManifest() async -> BEWebAppManifest?
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

## Parameters

- `completionHandler`: A closure that you call to supply the web app manifest to the system.

## Discussion

The system only calls this method in browser apps that include an alternative browser engine.

## See Also

### Providing information about a web app to the system

- [`getHomeScreenWebAppInfo(completionHandler:)`](gethomescreenwebappinfo(completionhandler_)~2177b2.md) — Provides information about a web app to the system.
- [`SFAddToHomeScreenInfo`](../sfaddtohomescreeninfo.md) — A class that provides information about a web app that someone adds to their Home Screen.
