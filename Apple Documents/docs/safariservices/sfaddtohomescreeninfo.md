---
title: "SFAddToHomeScreenInfo"
path: /documentation/safariservices/sfaddtohomescreeninfo
url: https://developer.apple.com/documentation/safariservices/sfaddtohomescreeninfo
kind: class
module: Safari Services
platforms: "iOS 18.2+, iPadOS 18.2+, visionOS 2.2+"
---

# SFAddToHomeScreenInfo

*Class*

A class that provides information about a web app that someone adds to their Home Screen.

**Availability:** iOS 18.2+, iPadOS 18.2+, visionOS 2.2+

```swift
class SFAddToHomeScreenInfo
```

## Overview

Create an instance of `SFAddToHomeScreenInfo` in your [`getHomeScreenWebAppInfo(completionHandler:)`](sfaddtohomescreenactivityitem/gethomescreenwebappinfo(completionhandler_)~2177b2.md) implementation. Configure the object with the web app’s manifest and the cookies your browser uses with the web app, then pass the object to the method’s completion handler.

## Topics

### Creating an information object

- [`init(manifest:)`](sfaddtohomescreeninfo/init(manifest_)~53a64c.md) — Initializes a Home Screen information object with the supplied web app manifest.

### Information about a web app

- [`manifest`](sfaddtohomescreeninfo/manifest.md)
- [`websiteCookies`](sfaddtohomescreeninfo/websitecookies.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Providing information about a web app to the system

- [`getHomeScreenWebAppInfo(completionHandler:)`](sfaddtohomescreenactivityitem/gethomescreenwebappinfo(completionhandler_)~2177b2.md) — Provides information about a web app to the system.
- [`getWebAppManifest(completionHandler:)`](sfaddtohomescreenactivityitem/getwebappmanifest(completionhandler_)~8dba21.md) — Provides the web app’s manifest to the system, if the bookmark represents a web app. *(deprecated)*
