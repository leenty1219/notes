---
title: "SFAddToHomeScreenActivityItem"
path: /documentation/safariservices/sfaddtohomescreenactivityitem
url: https://developer.apple.com/documentation/safariservices/sfaddtohomescreenactivityitem
kind: protocol
module: Safari Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, visionOS 1.1+"
---

# SFAddToHomeScreenActivityItem

*Protocol*

A protocol that describes a bookmark someone can add to their Home Screen.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, visionOS 1.1+

```swift
protocol SFAddToHomeScreenActivityItem : NSObjectProtocol
```

## Overview

To add a bookmark to someone’s Home Screen from your browser app, create an object that conforms to [`SFAddToHomeScreenActivityItem`](sfaddtohomescreenactivityitem.md) and present a [`UIActivityViewController`](../uikit/uiactivityviewcontroller.md) that includes the activity item.

If your browser app uses WebKit, [`SFAddToHomeScreenActivityItem`](sfaddtohomescreenactivityitem.md) always represents a bookmark. To let someone add a web app to their Home Screen, add a [`WKWebView`](../webkit/wkwebview.md) to the [`UIActivityViewController`](../uikit/uiactivityviewcontroller.md) activity items instead of a [`SFAddToHomeScreenActivityItem`](sfaddtohomescreenactivityitem.md). WebKit inspects the website’s metadata to decide whether the item represents a bookmark or a web app.

If your browser app includes an alternative browser engine, pass detailed information about the bookmark to [`getHomeScreenWebAppInfo(completionHandler:)`](sfaddtohomescreenactivityitem/gethomescreenwebappinfo(completionhandler_)~2177b2.md). If the bookmark represents a web app, include the web app manifest, and cookies that the system uses when someone opens the web app from their Home Screen.

> **Important**
>
>  [`SFAddToHomeScreenActivityItem`](sfaddtohomescreenactivityitem.md) is only available to web browsers. For more information on creating a web browser, see [Preparing your app to be the default web browser](../xcode/preparing-your-app-to-be-the-default-browser.md).

## Topics

### Describing a bookmark or web app

- [`iconItemProvider`](sfaddtohomescreenactivityitem/iconitemprovider.md) — An object that conveys the bookmark’s icon to the system.
- [`title`](sfaddtohomescreenactivityitem/title.md) — The bookmark’s title.
- [`url`](sfaddtohomescreenactivityitem/url.md) — The bookmark’s URL.

### Providing information about a web app to the system

- [`getHomeScreenWebAppInfo(completionHandler:)`](sfaddtohomescreenactivityitem/gethomescreenwebappinfo(completionhandler_)~2177b2.md) — Provides information about a web app to the system.
- [`SFAddToHomeScreenInfo`](sfaddtohomescreeninfo.md) — A class that provides information about a web app that someone adds to their Home Screen.
- [`getWebAppManifest(completionHandler:)`](sfaddtohomescreenactivityitem/getwebappmanifest(completionhandler_)~8dba21.md) — Provides the web app’s manifest to the system, if the bookmark represents a web app. *(deprecated)*

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
