---
title: "archiverData"
path: /documentation/foundation/nsarchiver/archiverdata
url: https://developer.apple.com/documentation/foundation/nsarchiver/archiverdata
kind: property
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# archiverData

*Instance Property*

The receiver’s archive data.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```swift
var archiverData: NSMutableData { get }
```

## Discussion

The returned data object is the same one specified as the argument to [`init(forWritingWith:)`](init(forwritingwith_)~5047bd.md). It contains whatever data has been encoded thus far by invocations of the various encoding methods. It is safest not to invoke this method until after [`encodeRootObject(_:)`](encoderootobject(__)~7aa60e.md) has returned. In other words, although it is possible for a class to invoke this method from within its [`encode(with:)`](../nscoding/encode(with_)~108736.md) method, that method must not alter the data.
