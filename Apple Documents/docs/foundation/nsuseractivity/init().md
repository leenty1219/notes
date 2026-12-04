---
title: "init()"
path: /documentation/foundation/nsuseractivity/init()
url: https://developer.apple.com/documentation/foundation/nsuseractivity/init()
kind: init
module: Foundation
platforms: "iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)"
---

# init()

*Initializer*

Creates a user activity object using the first activity type declared in the app’s information property list file.

**Availability:** iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)

```swift
convenience init()
```

## Return Value

An [`NSUserActivity`](../nsuseractivity.md) object.

## Discussion

This method retrieves the first string of the [NSUserActivityTypes](https://developer.apple.com/library/archive/documentation/General/Reference/InfoPlistKeyReference/Articles/CocoaKeys.html#//apple_ref/doc/uid/TP40009251-SW28) key declared in the app’s `Info.plist` file.
