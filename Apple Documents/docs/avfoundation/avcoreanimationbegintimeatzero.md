---
title: "AVCoreAnimationBeginTimeAtZero"
path: /documentation/avfoundation/avcoreanimationbegintimeatzero
url: https://developer.apple.com/documentation/avfoundation/avcoreanimationbegintimeatzero
kind: var
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# AVCoreAnimationBeginTimeAtZero

*Global Variable*

A value that sets an animation begin time to `0`.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
let AVCoreAnimationBeginTimeAtZero: CFTimeInterval
```

## Discussion

The constant is a small, non-zero, positive value which prevents CoreAnimation from replacing `0.0` with [`CACurrentMediaTime()`](../quartzcore/cacurrentmediatime().md).
