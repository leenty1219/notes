---
title: "preferredDynamicRange"
path: /documentation/coreimage/cisystemtonemap/preferreddynamicrange
url: https://developer.apple.com/documentation/coreimage/cisystemtonemap/preferreddynamicrange
kind: property
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# preferredDynamicRange

*Instance Property*

Specifies the preferred dynamic range behavior of the tone mapping. The value should be kCIDynamicRangeStandard, kCIDynamicRangeConstrainedHigh, kCIDynamicRangeHigh or nil.  If nil then it will behave as kCIDynamicRangeHigh.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var preferredDynamicRange: CIDynamicRangeOption? { get set }
```
