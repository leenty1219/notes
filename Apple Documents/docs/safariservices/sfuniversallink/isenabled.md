---
title: "isEnabled"
path: /documentation/safariservices/sfuniversallink/isenabled
url: https://developer.apple.com/documentation/safariservices/sfuniversallink/isenabled
kind: property
module: Safari Services
platforms: "macOS 10.15+"
---

# isEnabled

*Instance Property*

A flag that indicates whether the universal link is enabled.

**Availability:** macOS 10.15+

```swift
var isEnabled: Bool { get set }
```

## Discussion

This Boolean property indicates if the universal link is enabled.

When enabled, this property has two defined behaviors:

1. If an application opens the universal link, the system opens the link in the native application represented by the application URL property instead of the browser.
2. If a browser opens the universal link, it can choose to open the URL using [`open(_:withApplicationAt:configuration:completionHandler:)`](../../appkit/nsworkspace/open(__withapplicationat_configuration_completionhandler_)~68bc5d.md), or can present other information to the user as appropriate.

When this property is disabled, the browser simply opens the URL as it normally would.

## See Also

### Configuring Universal Links

- [`applicationURL`](applicationurl.md) — The URL to the app that can open this universal link.
- [`webpageURL`](webpageurl.md) — The URL specified when initializing the receiver.
