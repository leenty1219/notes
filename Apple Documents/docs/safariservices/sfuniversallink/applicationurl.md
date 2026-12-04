---
title: "applicationURL"
path: /documentation/safariservices/sfuniversallink/applicationurl
url: https://developer.apple.com/documentation/safariservices/sfuniversallink/applicationurl
kind: property
module: Safari Services
platforms: "macOS 10.15+"
---

# applicationURL

*Instance Property*

The URL to the app that can open this universal link.

**Availability:** macOS 10.15+

```swift
var applicationURL: URL { get }
```

## Discussion

The URL represents a location on the file system. You can retrieve additional information about this app using [`resourceValues(forKeys:)`](../../foundation/nsurl/resourcevalues(forkeys_)~816584.md).

## See Also

### Configuring Universal Links

- [`isEnabled`](isenabled.md) — A flag that indicates whether the universal link is enabled.
- [`webpageURL`](webpageurl.md) — The URL specified when initializing the receiver.
