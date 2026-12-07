---
title: "init(keyPath:)"
path: /documentation/quartzcore/capropertyanimation/init(keypath:)
url: https://developer.apple.com/documentation/quartzcore/capropertyanimation/init(keypath:)
kind: init
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# init(keyPath:)

*Initializer*

Creates and returns an `CAPropertyAnimation` instance for the specified key path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
convenience init(keyPath path: String?)
```

## Parameters

- `path`: The key path of the property to be animated.

## Return Value

A new instance of `CAPropertyAnimation` with the key path set to `keyPath`.
