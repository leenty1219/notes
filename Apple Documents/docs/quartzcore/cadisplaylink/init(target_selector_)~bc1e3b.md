---
title: "init(target:selector:)"
path: /documentation/quartzcore/cadisplaylink/init(target:selector:)
url: https://developer.apple.com/documentation/quartzcore/cadisplaylink/init(target:selector:)
kind: init
module: Core Animation
platforms: "iOS 3.1+, iPadOS 3.1+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+"
---

# init(target:selector:)

*Initializer*

Creates a display link for a target that calls its selector.

**Availability:** iOS 3.1+, iPadOS 3.1+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+

```swift
init(target: Any, selector sel: Selector)
```

## Parameters

- `target`: An object in your app that you want the system to notify each time it updates a display.
- `sel`: A selector instance that represents a method for `target`.

## Return Value

A new [`CADisplayLink`](../cadisplaylink.md) object.

## Discussion

The selector on the target must be a method with the following signature, where sender is the display link returned by this method.

**Swift**

```swift
@objc func selector(sender: CADisplayLink)
```

**Objective-C**

```objc
- (void) selector:(CADisplayLink *)sender;
```

The newly constructed display link retains the target.
