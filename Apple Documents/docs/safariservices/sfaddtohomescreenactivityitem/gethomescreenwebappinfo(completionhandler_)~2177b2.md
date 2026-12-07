---
title: "getHomeScreenWebAppInfo(completionHandler:)"
path: /documentation/safariservices/sfaddtohomescreenactivityitem/gethomescreenwebappinfo(completionhandler:)
url: https://developer.apple.com/documentation/safariservices/sfaddtohomescreenactivityitem/gethomescreenwebappinfo(completionhandler:)
kind: method
module: Safari Services
platforms: "iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, visionOS 2.2+"
---

# getHomeScreenWebAppInfo(completionHandler:)

*Instance Method*

Provides information about a web app to the system.

**Availability:** iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, visionOS 2.2+

```swift
optional func getHomeScreenWebAppInfo(completionHandler: @escaping @Sendable (SFAddToHomeScreenInfo?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

```swift
optional func homeScreenWebAppInfo() async -> SFAddToHomeScreenInfo?
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

## Parameters

- `completionHandler`: A closure that you call to supply the web app’s information to the system.

## Overview

Add information about the web app to a [`SFAddToHomeScreenInfo`](../sfaddtohomescreeninfo.md) object that you create, and pass it to the completion handler.

The system only calls this method in browser apps that include an alternative browser engine. If you implement this method, then the system doesn’t call your implementation of [`getWebAppManifest(completionHandler:)`](getwebappmanifest(completionhandler_)~8dba21.md).

## See Also

### Providing information about a web app to the system

- [`SFAddToHomeScreenInfo`](../sfaddtohomescreeninfo.md) — A class that provides information about a web app that someone adds to their Home Screen.
- [`getWebAppManifest(completionHandler:)`](getwebappmanifest(completionhandler_)~8dba21.md) — Provides the web app’s manifest to the system, if the bookmark represents a web app. *(deprecated)*
